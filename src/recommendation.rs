use crate::knowledge::KnowledgeGraph;
use crate::types::{LearningPathRecommendation, StudentMastery, MASTERY_THRESHOLD};
use std::collections::HashMap;

pub struct PathRecommender {
    mastery_threshold: f64,
}

impl PathRecommender {
    pub fn new() -> Self {
        Self {
            mastery_threshold: MASTERY_THRESHOLD,
        }
    }

    pub fn recommend_for_student(
        &self,
        student: &StudentMastery,
        knowledge_graph: &KnowledgeGraph,
    ) -> Option<LearningPathRecommendation> {
        let unmastered = self.get_unmastered_knowledge(student);

        if unmastered.is_empty() {
            return None;
        }

        let mut candidates: Vec<(String, String, f64, usize)> = Vec::new();

        for target_id in &unmastered {
            let prereqs = knowledge_graph.get_prerequisites(target_id);

            let mut unmastered_prereqs: Vec<(String, f64)> = Vec::new();
            let mut mastered_count = 0;

            for prereq in &prereqs {
                if let Some(mastery) = student.masteries.get(&prereq.id) {
                    if mastery.probability >= self.mastery_threshold {
                        mastered_count += 1;
                    } else {
                        unmastered_prereqs.push((prereq.id.clone(), mastery.probability));
                    }
                } else {
                    unmastered_prereqs.push((prereq.id.clone(), 0.5));
                }
            }

            if prereqs.is_empty() {
                let prob = student
                    .masteries
                    .get(target_id)
                    .map(|m| m.probability)
                    .unwrap_or(0.5);
                candidates.push((target_id.clone(), target_id.clone(), prob, 0));
            } else if !unmastered_prereqs.is_empty() {
                unmastered_prereqs.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());

                let (best_prereq, best_prob) = &unmastered_prereqs[0];
                candidates.push((
                    best_prereq.clone(),
                    target_id.clone(),
                    *best_prob,
                    mastered_count,
                ));
            }
        }

        if candidates.is_empty() {
            return None;
        }

        candidates.sort_by(|a, b| {
            b.2.partial_cmp(&a.2)
                .unwrap()
                .then_with(|| b.3.cmp(&a.3))
        });

        let best = &candidates[0];
        let recommended = &best.0;
        let target = &best.1;
        let current_prob = best.2;

        let reason = if recommended == target {
            format!(
                "{} 是基础知识点，没有前置依赖，现在开始学习最合适",
                self.get_knowledge_name(recommended, knowledge_graph)
            )
        } else {
            format!(
                "学完「{}」之后「{}」的前置就齐了，现在攻克「{}」性价比最高",
                self.get_knowledge_name(recommended, knowledge_graph),
                self.get_knowledge_name(target, knowledge_graph),
                self.get_knowledge_name(recommended, knowledge_graph)
            )
        };

        Some(LearningPathRecommendation {
            student_id: student.student_id.clone(),
            class_id: student.class_id.clone(),
            recommended_knowledge: recommended.clone(),
            reason,
            next_target: Some(target.clone()).filter(|t| t != recommended),
            current_probability: current_prob,
        })
    }

    fn get_knowledge_name(&self, id: &str, knowledge_graph: &KnowledgeGraph) -> String {
        knowledge_graph
            .get_point(id)
            .map(|p| p.name.clone())
            .unwrap_or_else(|| id.to_string())
    }

    fn get_unmastered_knowledge(&self, student: &StudentMastery) -> Vec<String> {
        student
            .masteries
            .iter()
            .filter(|(_, m)| m.probability < self.mastery_threshold)
            .map(|(id, _)| id.clone())
            .collect()
    }

    pub fn recommend_for_all(
        &self,
        students: &HashMap<String, StudentMastery>,
        knowledge_graph: &KnowledgeGraph,
    ) -> HashMap<String, LearningPathRecommendation> {
        let mut recommendations = HashMap::new();
        for (student_id, student) in students {
            if let Some(rec) = self.recommend_for_student(student, knowledge_graph) {
                recommendations.insert(student_id.clone(), rec);
            }
        }
        recommendations
    }

    pub fn group_recommendations_by_class(
        &self,
        recommendations: &HashMap<String, LearningPathRecommendation>,
    ) -> HashMap<String, Vec<LearningPathRecommendation>> {
        let mut map: HashMap<String, Vec<LearningPathRecommendation>> = HashMap::new();
        for rec in recommendations.values() {
            map.entry(rec.class_id.clone()).or_default().push(rec.clone());
        }
        map
    }
}

impl Default for PathRecommender {
    fn default() -> Self {
        Self::new()
    }
}
