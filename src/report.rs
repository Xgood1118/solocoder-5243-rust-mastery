use crate::knowledge::KnowledgeGraph;
use crate::types::{LearningPathRecommendation, StudentMastery, WeakPointWarning};
use std::collections::HashMap;

pub struct ReportGenerator {
    knowledge_graph: KnowledgeGraph,
}

impl ReportGenerator {
    pub fn new(knowledge_graph: KnowledgeGraph) -> Self {
        Self { knowledge_graph }
    }

    pub fn generate_class_report(
        &self,
        class_id: &str,
        students: &HashMap<String, StudentMastery>,
        warnings: &[WeakPointWarning],
        recommendations: &HashMap<String, LearningPathRecommendation>,
    ) -> String {
        let class_students: Vec<&StudentMastery> = students
            .values()
            .filter(|s| s.class_id == class_id)
            .collect();

        let class_warnings: Vec<&WeakPointWarning> =
            warnings.iter().filter(|w| w.class_id == class_id).collect();

        let class_recommendations: Vec<&LearningPathRecommendation> = recommendations
            .values()
            .filter(|r| r.class_id == class_id)
            .collect();

        let stuck_students: Vec<&WeakPointWarning> = class_warnings
            .iter()
            .filter(|w| w.is_stuck)
            .copied()
            .collect();

        let avg_mastery = if !class_students.is_empty() {
            let total: f64 = class_students
                .iter()
                .map(|s| {
                    let count = s.masteries.len() as f64;
                    if count > 0.0 {
                        s.masteries.values().map(|m| m.probability).sum::<f64>() / count
                    } else {
                        0.0
                    }
                })
                .sum();
            total / class_students.len() as f64
        } else {
            0.0
        };

        let mut html = String::new();
        html.push_str("<!DOCTYPE html>\n");
        html.push_str("<html lang=\"zh-CN\">\n<head>\n");
        html.push_str("<meta charset=\"UTF-8\">\n");
        html.push_str(&format!("<title>高一数学知识点掌握度报告 - {}班</title>\n", class_id));
        html.push_str("<style>\n");
        html.push_str("body { font-family: 'Microsoft YaHei', sans-serif; margin: 40px; background: #f5f7fa; color: #333; font-size: 18px; }\n");
        html.push_str("h1 { color: #2c3e50; font-size: 36px; border-bottom: 4px solid #3498db; padding-bottom: 15px; }\n");
        html.push_str("h2 { color: #34495e; font-size: 28px; margin-top: 40px; border-left: 6px solid #3498db; padding-left: 15px; }\n");
        html.push_str("h3 { color: #555; font-size: 22px; }\n");
        html.push_str(".summary { display: flex; gap: 30px; margin: 30px 0; flex-wrap: wrap; }\n");
        html.push_str(".summary-card { flex: 1; min-width: 200px; background: white; padding: 25px; border-radius: 12px; box-shadow: 0 4px 12px rgba(0,0,0,0.1); text-align: center; }\n");
        html.push_str(".summary-card .number { font-size: 48px; font-weight: bold; color: #3498db; }\n");
        html.push_str(".summary-card .label { font-size: 16px; color: #7f8c8d; margin-top: 8px; }\n");
        html.push_str(".warning { background: #ffebee; border-left: 6px solid #e74c3c; padding: 15px 20px; margin: 10px 0; border-radius: 8px; }\n");
        html.push_str(".warning.stuck { background: #ffcdd2; border-left-color: #c62828; }\n");
        html.push_str(".prob-bar { height: 24px; background: #e0e0e0; border-radius: 12px; overflow: hidden; display: inline-block; width: 200px; vertical-align: middle; margin: 0 15px; }\n");
        html.push_str(".prob-fill { height: 100%; border-radius: 12px; transition: width 0.3s; }\n");
        html.push_str(".prob-high { background: #27ae60; }\n");
        html.push_str(".prob-medium { background: #f39c12; }\n");
        html.push_str(".prob-low { background: #e74c3c; }\n");
        html.push_str(".student-card { background: white; padding: 25px; margin: 15px 0; border-radius: 12px; box-shadow: 0 2px 8px rgba(0,0,0,0.08); }\n");
        html.push_str(".recommend { background: #e8f5e9; border-left: 6px solid #27ae60; padding: 15px 20px; margin: 10px 0; border-radius: 8px; }\n");
        html.push_str(".recommend .reason { color: #2e7d32; font-style: italic; margin-top: 8px; font-size: 16px; }\n");
        html.push_str("table { width: 100%; border-collapse: collapse; margin: 20px 0; background: white; box-shadow: 0 2px 8px rgba(0,0,0,0.08); border-radius: 8px; overflow: hidden; }\n");
        html.push_str("th { background: #3498db; color: white; padding: 15px; text-align: left; font-size: 18px; }\n");
        html.push_str("td { padding: 12px 15px; border-bottom: 1px solid #ecf0f1; }\n");
        html.push_str("tr:hover { background: #f8f9fa; }\n");
        html.push_str(".stuck-badge { background: #e74c3c; color: white; padding: 4px 12px; border-radius: 12px; font-size: 14px; font-weight: bold; }\n");
        html.push_str(".section { margin-bottom: 50px; }\n");
        html.push_str("</style>\n");
        html.push_str("</head>\n<body>\n");

        html.push_str(&format!("<h1>📊 高一数学知识点掌握度分析报告 - {}班</h1>\n", class_id));

        html.push_str("<div class=\"section\">\n");
        html.push_str("<h2>📈 班级概况</h2>\n");
        html.push_str("<div class=\"summary\">\n");
        html.push_str(&format!(
            "<div class=\"summary-card\"><div class=\"number\">{}</div><div class=\"label\">学生人数</div></div>\n",
            class_students.len()
        ));
        html.push_str(&format!(
            "<div class=\"summary-card\"><div class=\"number\">{}</div><div class=\"label\">知识点总数</div></div>\n",
            self.knowledge_graph.get_all_points().len()
        ));
        html.push_str(&format!(
            "<div class=\"summary-card\"><div class=\"number\">{:.1}%</div><div class=\"label\">平均掌握度</div></div>\n",
            avg_mastery * 100.0
        ));
        html.push_str(&format!(
            "<div class=\"summary-card\"><div class=\"number\">{}</div><div class=\"label\">薄弱知识点</div></div>\n",
            class_warnings.len()
        ));
        html.push_str(&format!(
            "<div class=\"summary-card\"><div class=\"number\">{}</div><div class=\"label\">断层学生</div></div>\n",
            stuck_students.len()
        ));
        html.push_str("</div>\n");
        html.push_str("</div>\n");

        html.push_str("<div class=\"section\">\n");
        html.push_str("<h2>⚠️ 薄弱知识点预警</h2>\n");
        if class_warnings.is_empty() {
            html.push_str("<p>太棒了！没有薄弱知识点。</p>\n");
        } else {
            html.push_str("<table>\n");
            html.push_str("<tr><th>学生ID</th><th>知识点</th><th>掌握概率</th><th>薄弱前置</th><th>状态</th></tr>\n");
            for w in &class_warnings {
                let kp_name = self
                    .knowledge_graph
                    .get_point(&w.knowledge_id)
                    .map(|p| p.name.clone())
                    .unwrap_or_else(|| w.knowledge_id.clone());

                let prob_class = if w.probability < 0.3 {
                    "prob-low"
                } else if w.probability < 0.5 {
                    "prob-medium"
                } else {
                    "prob-high"
                };

                let stuck_badge = if w.is_stuck {
                    format!("<span class=\"stuck-badge\">断层 {}天</span>", w.stuck_days)
                } else {
                    String::new()
                };

                let weak_prereqs_display = if w.weak_prerequisites.is_empty() {
                    "无".to_string()
                } else {
                    w.weak_prerequisites
                        .iter()
                        .map(|id| {
                            self.knowledge_graph
                                .get_point(id)
                                .map(|p| p.name.clone())
                                .unwrap_or_else(|| id.clone())
                        })
                        .collect::<Vec<_>>()
                        .join("、")
                };

                html.push_str(&format!(
                    "<tr class=\"{}\"><td>{}</td><td>{}</td><td><div class=\"prob-bar\"><div class=\"prob-fill {}\" style=\"width:{:.1}%\"></div></div>{:.1}%</td><td>{}</td><td>{}</td></tr>\n",
                    if w.is_stuck { "warning stuck" } else { "warning" },
                    w.student_id,
                    kp_name,
                    prob_class,
                    w.probability * 100.0,
                    w.probability * 100.0,
                    weak_prereqs_display,
                    stuck_badge
                ));
            }
            html.push_str("</table>\n");
        }
        html.push_str("</div>\n");

        html.push_str("<div class=\"section\">\n");
        html.push_str("<h2>🚩 断层学生名单</h2>\n");
        if stuck_students.is_empty() {
            html.push_str("<p>没有断层学生。</p>\n");
        } else {
            html.push_str("<table>\n");
            html.push_str("<tr><th>学生ID</th><th>卡住的知识点</th><th>卡住天数</th><th>当前掌握概率</th></tr>\n");
            for w in &stuck_students {
                let kp_name = self
                    .knowledge_graph
                    .get_point(&w.knowledge_id)
                    .map(|p| p.name.clone())
                    .unwrap_or_else(|| w.knowledge_id.clone());
                html.push_str(&format!(
                    "<tr><td>{}</td><td>{}</td><td>{}天</td><td>{:.1}%</td></tr>\n",
                    w.student_id,
                    kp_name,
                    w.stuck_days,
                    w.probability * 100.0
                ));
            }
            html.push_str("</table>\n");
        }
        html.push_str("</div>\n");

        html.push_str("<div class=\"section\">\n");
        html.push_str("<h2>🎯 学习路径推荐</h2>\n");
        if class_recommendations.is_empty() {
            html.push_str("<p>所有知识点都已掌握！</p>\n");
        } else {
            html.push_str("<table>\n");
            html.push_str("<tr><th>学生ID</th><th>推荐学习知识点</th><th>当前掌握度</th><th>推荐理由</th></tr>\n");
            for r in &class_recommendations {
                let kp_name = self
                    .knowledge_graph
                    .get_point(&r.recommended_knowledge)
                    .map(|p| p.name.clone())
                    .unwrap_or_else(|| r.recommended_knowledge.clone());
                html.push_str(&format!(
                    "<tr><td>{}</td><td><strong>{}</strong></td><td>{:.1}%</td><td class=\"reason\">{}</td></tr>\n",
                    r.student_id,
                    kp_name,
                    r.current_probability * 100.0,
                    r.reason
                ));
            }
            html.push_str("</table>\n");
        }
        html.push_str("</div>\n");

        html.push_str("<div class=\"section\">\n");
        html.push_str("<h2>📋 各学生掌握详情</h2>\n");
        for student in &class_students {
            html.push_str(&format!("<div class=\"student-card\">\n"));
            html.push_str(&format!("<h3>学生 {}</h3>\n", student.student_id));

            let mut sorted_masteries: Vec<_> = student.masteries.values().collect();
            sorted_masteries.sort_by(|a, b| b.probability.partial_cmp(&a.probability).unwrap());

            html.push_str("<table>\n");
            html.push_str("<tr><th>知识点</th><th>所属章节</th><th>掌握概率</th><th>答题次数</th></tr>\n");
            for m in &sorted_masteries {
                let kp = self.knowledge_graph.get_point(&m.knowledge_id);
                let kp_name = kp.map(|p| p.name.clone()).unwrap_or_else(|| m.knowledge_id.clone());
                let chapter = kp.map(|p| p.chapter.clone()).unwrap_or_default();

                let prob_class = if m.probability >= 0.7 {
                    "prob-high"
                } else if m.probability >= 0.4 {
                    "prob-medium"
                } else {
                    "prob-low"
                };

                html.push_str(&format!(
                    "<tr><td>{}</td><td>{}</td><td><div class=\"prob-bar\"><div class=\"prob-fill {}\" style=\"width:{:.1}%\"></div></div>{:.1}%</td><td>{}</td></tr>\n",
                    kp_name,
                    chapter,
                    prob_class,
                    m.probability * 100.0,
                    m.probability * 100.0,
                    m.answer_count
                ));
            }
            html.push_str("</table>\n");

            if let Some(rec) = recommendations.get(&student.student_id) {
                html.push_str(&format!(
                    "<div class=\"recommend\"><strong>💡 推荐下一步学习：</strong>{}{}<div class=\"reason\">{}</div></div>\n",
                    self.knowledge_graph
                        .get_point(&rec.recommended_knowledge)
                        .map(|p| p.name.clone())
                        .unwrap_or_else(|| rec.recommended_knowledge.clone()),
                    rec.next_target
                        .as_ref()
                        .map(|t| format!("（为学「{}」打基础）",
                            self.knowledge_graph
                                .get_point(t)
                                .map(|p| p.name.clone())
                                .unwrap_or_else(|| t.clone())))
                        .unwrap_or_default(),
                    rec.reason
                ));
            }

            html.push_str("</div>\n");
        }
        html.push_str("</div>\n");

        html.push_str("</body>\n</html>");

        html
    }

    pub fn generate_all_classes_report(
        &self,
        students: &HashMap<String, StudentMastery>,
        warnings: &[WeakPointWarning],
        recommendations: &HashMap<String, LearningPathRecommendation>,
    ) -> String {
        let mut class_ids: Vec<String> = students
            .values()
            .map(|s| s.class_id.clone())
            .collect();
        class_ids.sort();
        class_ids.dedup();

        let mut html = String::new();
        html.push_str("<!DOCTYPE html>\n");
        html.push_str("<html lang=\"zh-CN\">\n<head>\n");
        html.push_str("<meta charset=\"UTF-8\">\n");
        html.push_str("<title>高一数学知识点掌握度总报告</title>\n");
        html.push_str("<style>\n");
        html.push_str("body { font-family: 'Microsoft YaHei', sans-serif; margin: 40px; background: #f5f7fa; color: #333; font-size: 18px; }\n");
        html.push_str("h1 { color: #2c3e50; font-size: 36px; border-bottom: 4px solid #3498db; padding-bottom: 15px; }\n");
        html.push_str("h2 { color: #34495e; font-size: 28px; margin-top: 40px; }\n");
        html.push_str(".nav { display: flex; gap: 15px; margin: 30px 0; flex-wrap: wrap; }\n");
        html.push_str(".nav a { padding: 12px 25px; background: #3498db; color: white; text-decoration: none; border-radius: 8px; font-size: 18px; }\n");
        html.push_str(".nav a:hover { background: #2980b9; }\n");
        html.push_str(".summary-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(250px, 1fr)); gap: 20px; margin: 30px 0; }\n");
        html.push_str(".class-card { background: white; padding: 25px; border-radius: 12px; box-shadow: 0 4px 12px rgba(0,0,0,0.1); }\n");
        html.push_str(".class-card h3 { margin-top: 0; color: #2c3e50; font-size: 24px; border-bottom: 3px solid #3498db; padding-bottom: 10px; }\n");
        html.push_str(".stat-row { display: flex; justify-content: space-between; padding: 8px 0; }\n");
        html.push_str(".stat-label { color: #7f8c8d; }\n");
        html.push_str(".stat-value { font-weight: bold; color: #2c3e50; }\n");
        html.push_str(".stat-value.warning { color: #e74c3c; }\n");
        html.push_str("</style>\n");
        html.push_str("</head>\n<body>\n");

        html.push_str("<h1>📊 高一数学知识点掌握度总报告</h1>\n");

        html.push_str("<h2>🏫 班级导航</h2>\n");
        html.push_str("<div class=\"nav\">\n");
        for class_id in &class_ids {
            html.push_str(&format!(
                "<a href=\"#class-{}\">{}班</a>\n",
                class_id, class_id
            ));
        }
        html.push_str("</div>\n");

        html.push_str("<h2>📈 各班级概览</h2>\n");
        html.push_str("<div class=\"summary-grid\">\n");
        for class_id in &class_ids {
            let class_students: Vec<&StudentMastery> = students
                .values()
                .filter(|s| s.class_id == *class_id)
                .collect();

            let class_warnings: Vec<&WeakPointWarning> =
                warnings.iter().filter(|w| w.class_id == *class_id).collect();

            let stuck_count = class_warnings.iter().filter(|w| w.is_stuck).count();

            let avg_mastery = if !class_students.is_empty() {
                let total: f64 = class_students
                    .iter()
                    .map(|s| {
                        let count = s.masteries.len() as f64;
                        if count > 0.0 {
                            s.masteries.values().map(|m| m.probability).sum::<f64>() / count
                        } else {
                            0.0
                        }
                    })
                    .sum();
                total / class_students.len() as f64
            } else {
                0.0
            };

            html.push_str(&format!("<div class=\"class-card\" id=\"class-{}\">\n", class_id));
            html.push_str(&format!("<h3>{}班</h3>\n", class_id));
            html.push_str("<div class=\"stat-row\"><span class=\"stat-label\">学生人数</span>");
            html.push_str(&format!(
                "<span class=\"stat-value\">{}</span></div>\n",
                class_students.len()
            ));
            html.push_str("<div class=\"stat-row\"><span class=\"stat-label\">平均掌握度</span>");
            html.push_str(&format!(
                "<span class=\"stat-value\">{:.1}%</span></div>\n",
                avg_mastery * 100.0
            ));
            html.push_str("<div class=\"stat-row\"><span class=\"stat-label\">薄弱知识点</span>");
            html.push_str(&format!(
                "<span class=\"stat-value {}\">{}</span></div>\n",
                if class_warnings.len() > 10 {
                    "warning"
                } else {
                    ""
                },
                class_warnings.len()
            ));
            html.push_str("<div class=\"stat-row\"><span class=\"stat-label\">断层学生</span>");
            html.push_str(&format!(
                "<span class=\"stat-value {}\">{}</span></div>\n",
                if stuck_count > 3 { "warning" } else { "" },
                stuck_count
            ));
            html.push_str("</div>\n");
        }
        html.push_str("</div>\n");

        for class_id in &class_ids {
            let class_report =
                self.generate_class_report(class_id, students, warnings, recommendations);
            let body_start = class_report.find("<body>").unwrap_or(0) + 6;
            let body_end = class_report.find("</body>").unwrap_or(class_report.len());
            html.push_str(&format!(
                "<div class=\"section\" id=\"class-{}-detail\">{}</div>\n",
                class_id,
                &class_report[body_start..body_end]
            ));
        }

        html.push_str("</body>\n</html>");

        html
    }
}
