use crate::types::AnswerRecord;
use std::collections::HashMap;
use std::error::Error;
use std::path::Path;

pub struct AnswerRecordStore {
    records: Vec<AnswerRecord>,
}

impl AnswerRecordStore {
    pub fn new() -> Self {
        Self {
            records: Vec::new(),
        }
    }

    pub fn from_records(records: Vec<AnswerRecord>) -> Self {
        Self { records }
    }

    pub fn add_records(&mut self, mut new_records: Vec<AnswerRecord>) {
        self.records.append(&mut new_records);
    }

    pub fn all_records(&self) -> &[AnswerRecord] {
        &self.records
    }

    pub fn group_by_student(&self) -> HashMap<String, Vec<&AnswerRecord>> {
        let mut map: HashMap<String, Vec<&AnswerRecord>> = HashMap::new();
        for record in &self.records {
            map.entry(record.student_id.clone())
                .or_default()
                .push(record);
        }
        map
    }

    pub fn group_by_class(&self) -> HashMap<String, Vec<&AnswerRecord>> {
        let mut map: HashMap<String, Vec<&AnswerRecord>> = HashMap::new();
        for record in &self.records {
            map.entry(record.class_id.clone())
                .or_default()
                .push(record);
        }
        map
    }

    pub fn group_by_student_knowledge(&self) -> HashMap<(String, String), Vec<&AnswerRecord>> {
        let mut map: HashMap<(String, String), Vec<&AnswerRecord>> = HashMap::new();
        for record in &self.records {
            let key = (record.student_id.clone(), record.knowledge_id.clone());
            map.entry(key).or_default().push(record);
        }
        map
    }

    pub fn sorted_by_time(&self) -> Vec<&AnswerRecord> {
        let mut records: Vec<&AnswerRecord> = self.records.iter().collect();
        records.sort_by_key(|r| r.timestamp);
        records
    }

    pub fn get_student_classes(&self) -> HashMap<String, String> {
        let mut map = HashMap::new();
        for record in &self.records {
            map.insert(record.student_id.clone(), record.class_id.clone());
        }
        map
    }

    pub fn get_all_students(&self) -> Vec<String> {
        let mut students: Vec<String> = self
            .records
            .iter()
            .map(|r| r.student_id.clone())
            .collect();
        students.sort();
        students.dedup();
        students
    }

    pub fn get_all_classes(&self) -> Vec<String> {
        let mut classes: Vec<String> = self
            .records
            .iter()
            .map(|r| r.class_id.clone())
            .collect();
        classes.sort();
        classes.dedup();
        classes
    }
}

impl Default for AnswerRecordStore {
    fn default() -> Self {
        Self::new()
    }
}

pub fn load_answer_records(path: &str) -> Result<AnswerRecordStore, Box<dyn Error>> {
    let path = Path::new(path);
    if path.is_dir() {
        let mut store = AnswerRecordStore::new();
        for entry in std::fs::read_dir(path)? {
            let entry = entry?;
            let file_path = entry.path();
            if file_path.extension().and_then(|s| s.to_str()) == Some("json") {
                let content = std::fs::read_to_string(&file_path)?;
                let records: Vec<AnswerRecord> = serde_json::from_str(&content)?;
                store.add_records(records);
            }
        }
        Ok(store)
    } else {
        let content = std::fs::read_to_string(path)?;
        let records: Vec<AnswerRecord> = serde_json::from_str(&content)?;
        Ok(AnswerRecordStore::from_records(records))
    }
}

pub fn load_answer_records_from_files(paths: &[String]) -> Result<AnswerRecordStore, Box<dyn Error>> {
    let mut store = AnswerRecordStore::new();
    for path in paths {
        let file_store = load_answer_records(path)?;
        store.add_records(file_store.records().to_vec());
    }
    Ok(store)
}

impl AnswerRecordStore {
    pub fn records(&self) -> &[AnswerRecord] {
        &self.records
    }
}
