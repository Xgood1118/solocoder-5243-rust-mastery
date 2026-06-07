use crate::answer_record::AnswerRecordStore;
use crate::knowledge::KnowledgeGraph;
use crate::types::{
    MasteryResult, StudentMastery, BAYESIAN_STRENGTH, FORGETTING_DAYS_THRESHOLD,
    FORGETTING_RATE, PRIOR_PROBABILITY,
};
use chrono::{DateTime, Utc};
use std::collections::HashMap;

pub struct MasteryCalculator {
    prior_probability: f64,
    bayesian_strength: f64,
    forgetting_days_threshold: i64,
    forgetting_rate: f64,
}

impl MasteryCalculator {
    pub fn new() -> Self {
        Self {
            prior_probability: PRIOR_PROBABILITY,
            bayesian_strength: BAYESIAN_STRENGTH,
            forgetting_days_threshold: FORGETTING_DAYS_THRESHOLD,
            forgetting_rate: FORGETTING_RATE,
        }
    }

    pub fn calculate_mastery(
        &self,
        record_store: &AnswerRecordStore,
        knowledge_graph: &KnowledgeGraph,
    ) -> HashMap<String, StudentMastery> {
        let student_classes = record_store.get_student_classes();
        let all_students = record_store.get_all_students();
        let grouped = record_store.group_by_student_knowledge();

        let mut student_masteries: HashMap<String, StudentMastery> = HashMap::new();

        for student_id in &all_students {
            let class_id = student_classes.get(student_id).cloned().unwrap_or_default();
            let mut masteries: HashMap<String, MasteryResult> = HashMap::new();

            for kp in knowledge_graph.get_all_points() {
                let key = (student_id.clone(), kp.id.clone());
                let records = grouped.get(&key).map(|v| v.as_slice()).unwrap_or(&[]);

                let (probability, last_answer_time, answer_count) =
                    self.calculate_single_mastery(records, Utc::now());

                masteries.insert(
                    kp.id.clone(),
                    MasteryResult {
                        student_id: student_id.clone(),
                        class_id: class_id.clone(),
                        knowledge_id: kp.id.clone(),
                        probability,
                        last_answer_time,
                        answer_count,
                    },
                );
            }

            student_masteries.insert(
                student_id.clone(),
                StudentMastery {
                    student_id: student_id.clone(),
                    class_id,
                    masteries,
                },
            );
        }

        student_masteries
    }

    fn calculate_single_mastery(
        &self,
        records: &[&crate::types::AnswerRecord],
        now: DateTime<Utc>,
    ) -> (f64, Option<DateTime<Utc>>, usize) {
        if records.is_empty() {
            return (self.prior_probability, None, 0);
        }

        let mut sorted_records: Vec<&crate::types::AnswerRecord> = records.to_vec();
        sorted_records.sort_by_key(|r| r.timestamp);

        let mut probability = self.prior_probability;

        for record in &sorted_records {
            if record.is_correct {
                probability += self.bayesian_strength * (1.0 - probability);
            } else {
                probability -= self.bayesian_strength * probability;
            }
        }

        let last_time = sorted_records.last().map(|r| r.timestamp);
        let answer_count = sorted_records.len();

        if let Some(last) = last_time {
            let days_since = (now - last).num_days();
            if days_since > self.forgetting_days_threshold && probability > self.prior_probability {
                let extra_days = days_since - self.forgetting_days_threshold;
                let decay_factor =
                    (-extra_days as f64 * self.forgetting_rate / 10.0).exp();
                probability =
                    self.prior_probability + (probability - self.prior_probability) * decay_factor;
                if probability < self.prior_probability {
                    probability = self.prior_probability;
                }
            }
        }

        (probability, last_time, answer_count)
    }

    pub fn with_prior(mut self, prior: f64) -> Self {
        self.prior_probability = prior;
        self
    }

    pub fn with_strength(mut self, strength: f64) -> Self {
        self.bayesian_strength = strength;
        self
    }
}

impl Default for MasteryCalculator {
    fn default() -> Self {
        Self::new()
    }
}
