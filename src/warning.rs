use crate::knowledge::KnowledgeGraph;
use crate::types::{
    StudentMastery, WeakPointWarning, WARNING_THRESHOLD, STUCK_DAYS_THRESHOLD,
    MASTERY_THRESHOLD,
};
use chrono::Utc;
use std::collections::{HashMap, HashSet};

pub struct WarningAnalyzer {
    warning_threshold: f64,
    stuck_days_threshold: i64,
    mastery_threshold: f64,
}

impl WarningAnalyzer {
    pub fn new() -> Self {
        Self {
            warning_threshold: WARNING_THRESHOLD,
            stuck_days_threshold: STUCK_DAYS_THRESHOLD,
            mastery_threshold: MASTERY_THRESHOLD,
        }
    }

    pub fn find_weak_points(
        &self,
        student_masteries: &HashMap<String, StudentMastery>,
        knowledge_graph: &KnowledgeGraph,
    ) -> Vec<WeakPointWarning> {
        let mut warnings = Vec::new();
        let now = Utc::now();

        for (student_id, student) in student_masteries {
            for (knowledge_id, mastery) in &student.masteries {
                if mastery.probability < self.warning_threshold {
                    let weak_prereqs = self.find_weak_prerequisites(
                        knowledge_id,
                        &student.masteries,
                        knowledge_graph,
                    );

                    let is_stuck = self.is_stuck(knowledge_id, student, knowledge_graph);

                    let stuck_days = if let Some(last_time) = mastery.last_answer_time {
                        (now - last_time).num_days()
                    } else {
                        0
                    };

                    warnings.push(WeakPointWarning {
                        student_id: student_id.clone(),
                        class_id: student.class_id.clone(),
                        knowledge_id: knowledge_id.clone(),
                        probability: mastery.probability,
                        weak_prerequisites: weak_prereqs,
                        is_stuck,
                        stuck_days,
                    });
                }
            }
        }

        warnings
    }

    fn find_weak_prerequisites(
        &self,
        knowledge_id: &str,
        masteries: &HashMap<String, crate::types::MasteryResult>,
        knowledge_graph: &KnowledgeGraph,
    ) -> Vec<String> {
        let mut weak_set = HashSet::new();
        self.collect_weak_prereqs_recursive(
            knowledge_id,
            masteries,
            knowledge_graph,
            &mut weak_set,
        );
        let mut result: Vec<String> = weak_set.into_iter().collect();
        result.sort();
        result
    }

    fn collect_weak_prereqs_recursive(
        &self,
        knowledge_id: &str,
        masteries: &HashMap<String, crate::types::MasteryResult>,
        knowledge_graph: &KnowledgeGraph,
        weak_set: &mut HashSet<String>,
    ) {
        let prereqs = knowledge_graph.get_prerequisites(knowledge_id);
        for prereq in prereqs {
            if let Some(mastery) = masteries.get(&prereq.id) {
                if mastery.probability < self.mastery_threshold {
                    weak_set.insert(prereq.id.clone());
                    self.collect_weak_prereqs_recursive(
                        &prereq.id,
                        masteries,
                        knowledge_graph,
                        weak_set,
                    );
                }
            }
        }
    }

    fn is_stuck(
        &self,
        knowledge_id: &str,
        student: &StudentMastery,
        knowledge_graph: &KnowledgeGraph,
    ) -> bool {
        let prereqs = knowledge_graph.get_prerequisites(knowledge_id);

        let all_prereqs_mastered = prereqs.iter().all(|p| {
            student
                .masteries
                .get(&p.id)
                .map(|m| m.probability >= self.mastery_threshold)
                .unwrap_or(false)
        });

        if !all_prereqs_mastered {
            return false;
        }

        if let Some(mastery) = student.masteries.get(knowledge_id) {
            if let Some(last_time) = mastery.last_answer_time {
                let days = (Utc::now() - last_time).num_days();
                return days >= self.stuck_days_threshold
                    && mastery.probability < self.mastery_threshold;
            }
        }

        false
    }

    pub fn get_stuck_students(
        &self,
        warnings: &[WeakPointWarning],
    ) -> HashMap<String, Vec<String>> {
        let mut map: HashMap<String, Vec<String>> = HashMap::new();
        for warning in warnings {
            if warning.is_stuck {
                map.entry(warning.knowledge_id.clone())
                    .or_default()
                    .push(warning.student_id.clone());
            }
        }
        for students in map.values_mut() {
            students.sort();
            students.dedup();
        }
        map
    }

    pub fn group_warnings_by_class(
        &self,
        warnings: &[WeakPointWarning],
    ) -> HashMap<String, Vec<WeakPointWarning>> {
        let mut map: HashMap<String, Vec<WeakPointWarning>> = HashMap::new();
        for warning in warnings {
            map.entry(warning.class_id.clone())
                .or_default()
                .push(warning.clone());
        }
        map
    }
}

impl Default for WarningAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}
