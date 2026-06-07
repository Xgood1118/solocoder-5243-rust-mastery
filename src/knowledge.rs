use crate::types::KnowledgePoint;
use petgraph::algo::is_cyclic_directed;
use petgraph::graph::{DiGraph, NodeIndex};
use std::collections::HashMap;
use std::error::Error;

#[derive(Debug, Clone)]
pub struct KnowledgeGraph {
    pub points: HashMap<String, KnowledgePoint>,
    graph: DiGraph<String, ()>,
    node_indices: HashMap<String, NodeIndex>,
}

impl KnowledgeGraph {
    pub fn new() -> Self {
        Self {
            points: HashMap::new(),
            graph: DiGraph::new(),
            node_indices: HashMap::new(),
        }
    }

    pub fn from_points(points: Vec<KnowledgePoint>) -> Result<Self, Box<dyn Error>> {
        let mut kg = Self::new();
        for point in points {
            kg.add_point(point)?;
        }
        Ok(kg)
    }

    pub fn add_point(&mut self, point: KnowledgePoint) -> Result<(), Box<dyn Error>> {
        if self.points.contains_key(&point.id) {
            return Err(format!("知识点 {} 已存在", point.id).into());
        }

        for prereq in &point.prerequisites {
            if !self.points.contains_key(prereq) {
                return Err(format!("前置知识点 {} 不存在", prereq).into());
            }
        }

        let idx = self.graph.add_node(point.id.clone());
        self.node_indices.insert(point.id.clone(), idx);

        for prereq in &point.prerequisites {
            let prereq_idx = self.node_indices.get(prereq).unwrap();
            self.graph.add_edge(*prereq_idx, idx, ());
        }

        if is_cyclic_directed(&self.graph) {
            self.graph.remove_node(idx);
            self.node_indices.remove(&point.id);
            return Err(format!("添加知识点 {} 会导致依赖环", point.id).into());
        }

        self.points.insert(point.id.clone(), point);

        Ok(())
    }

    pub fn remove_point(&mut self, id: &str) -> Result<(), Box<dyn Error>> {
        if !self.points.contains_key(id) {
            return Err(format!("知识点 {} 不存在", id).into());
        }

        let dependents: Vec<String> = self
            .points
            .values()
            .filter(|p| p.prerequisites.contains(&id.to_string()))
            .map(|p| p.id.clone())
            .collect();

        if !dependents.is_empty() {
            return Err(format!(
                "无法删除知识点 {}，以下知识点依赖它: {:?}",
                id, dependents
            )
            .into());
        }

        let idx = self.node_indices.remove(id).unwrap();
        self.graph.remove_node(idx);
        self.points.remove(id);

        Ok(())
    }

    pub fn merge_points(
        &mut self,
        ids: Vec<String>,
        new_id: String,
        new_name: String,
    ) -> Result<(), Box<dyn Error>> {
        if ids.len() < 2 {
            return Err("至少需要两个知识点才能合并".into());
        }

        if self.points.contains_key(&new_id) {
            return Err(format!("新知识点 ID {} 已存在", new_id).into());
        }

        for id in &ids {
            if !self.points.contains_key(id) {
                return Err(format!("知识点 {} 不存在", id).into());
            }
        }

        let mut all_prerequisites: Vec<String> = Vec::new();
        let mut chapters: Vec<String> = Vec::new();

        for id in &ids {
            let point = self.points.get(id).unwrap();
            chapters.push(point.chapter.clone());
            for prereq in &point.prerequisites {
                if !ids.contains(prereq) && !all_prerequisites.contains(prereq) {
                    all_prerequisites.push(prereq.clone());
                }
            }
        }

        let chapter = chapters.first().unwrap().clone();

        let new_point = KnowledgePoint {
            id: new_id.clone(),
            name: new_name,
            chapter,
            prerequisites: all_prerequisites,
        };

        self.add_point(new_point)?;

        for (_, point) in self.points.iter_mut() {
            if ids.contains(&point.id) {
                continue;
            }
            let mut has_change = false;
            let mut new_prereqs: Vec<String> = point
                .prerequisites
                .iter()
                .filter_map(|p| {
                    if ids.contains(p) {
                        has_change = true;
                        None
                    } else {
                        Some(p.clone())
                    }
                })
                .collect();
            if has_change {
                if !new_prereqs.contains(&new_id) {
                    new_prereqs.push(new_id.clone());
                }
                point.prerequisites = new_prereqs;

                let point_idx = self.node_indices.get(&point.id).unwrap();
                let new_idx = self.node_indices.get(&new_id).unwrap();
                self.graph.add_edge(*new_idx, *point_idx, ());
            }
        }

        for id in &ids {
            let idx = self.node_indices.remove(id).unwrap();
            self.graph.remove_node(idx);
            self.points.remove(id);
        }

        if is_cyclic_directed(&self.graph) {
            return Err("合并后产生了依赖环".into());
        }

        Ok(())
    }

    pub fn get_all_points(&self) -> Vec<&KnowledgePoint> {
        self.points.values().collect()
    }

    pub fn get_point(&self, id: &str) -> Option<&KnowledgePoint> {
        self.points.get(id)
    }

    pub fn get_prerequisites(&self, id: &str) -> Vec<&KnowledgePoint> {
        if let Some(point) = self.points.get(id) {
            point
                .prerequisites
                .iter()
                .filter_map(|pid| self.points.get(pid))
                .collect()
        } else {
            Vec::new()
        }
    }

    pub fn get_descendants(&self, id: &str) -> Vec<String> {
        let mut result = Vec::new();
        if let Some(&start_idx) = self.node_indices.get(id) {
            let mut stack = vec![start_idx];
            while let Some(idx) = stack.pop() {
                for neighbor in self.graph.neighbors_directed(idx, petgraph::Direction::Outgoing) {
                    let neighbor_id = self.graph[neighbor].clone();
                    if !result.contains(&neighbor_id) {
                        result.push(neighbor_id.clone());
                        stack.push(neighbor);
                    }
                }
            }
        }
        result
    }

    pub fn has_cycle(&self) -> bool {
        is_cyclic_directed(&self.graph)
    }

    pub fn topological_order(&self) -> Vec<String> {
        use petgraph::algo::toposort;
        match toposort(&self.graph, None) {
            Ok(order) => order
                .into_iter()
                .map(|idx| self.graph[idx].clone())
                .collect(),
            Err(_) => Vec::new(),
        }
    }
}

impl Default for KnowledgeGraph {
    fn default() -> Self {
        Self::new()
    }
}

pub fn load_knowledge_from_json(path: &str) -> Result<KnowledgeGraph, Box<dyn Error>> {
    let content = std::fs::read_to_string(path)?;
    let points: Vec<KnowledgePoint> = serde_json::from_str(&content)?;
    KnowledgeGraph::from_points(points)
}
