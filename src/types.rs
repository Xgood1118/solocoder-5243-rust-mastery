use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgePoint {
    pub id: String,
    pub name: String,
    pub chapter: String,
    pub prerequisites: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnswerRecord {
    pub student_id: String,
    pub class_id: String,
    pub knowledge_id: String,
    pub is_correct: bool,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MasteryResult {
    pub student_id: String,
    pub class_id: String,
    pub knowledge_id: String,
    pub probability: f64,
    pub last_answer_time: Option<DateTime<Utc>>,
    pub answer_count: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct StudentMastery {
    pub student_id: String,
    pub class_id: String,
    pub masteries: HashMap<String, MasteryResult>,
}

#[derive(Debug, Clone, Serialize)]
pub struct WeakPointWarning {
    pub student_id: String,
    pub class_id: String,
    pub knowledge_id: String,
    pub probability: f64,
    pub weak_prerequisites: Vec<String>,
    pub is_stuck: bool,
    pub stuck_days: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct LearningPathRecommendation {
    pub student_id: String,
    pub class_id: String,
    pub recommended_knowledge: String,
    pub reason: String,
    pub next_target: Option<String>,
    pub current_probability: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassAnalysis {
    pub class_id: String,
    pub students: Vec<String>,
    pub weak_points: Vec<WeakPointWarning>,
    pub stuck_students: Vec<String>,
}

pub const MASTERY_THRESHOLD: f64 = 0.7;
pub const WARNING_THRESHOLD: f64 = 0.4;
pub const STUCK_DAYS_THRESHOLD: i64 = 60;
pub const FORGETTING_DAYS_THRESHOLD: i64 = 30;
pub const FORGETTING_RATE: f64 = 0.1;
pub const PRIOR_PROBABILITY: f64 = 0.5;
pub const BAYESIAN_STRENGTH: f64 = 0.1;
