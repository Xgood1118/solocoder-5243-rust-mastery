use actix_web::{web, App, HttpResponse, HttpServer, Responder};
use clap::{Parser, Subcommand};
use math_mastery::answer_record::{load_answer_records, AnswerRecordStore};
use math_mastery::knowledge::{load_knowledge_from_json, KnowledgeGraph};
use math_mastery::mastery::MasteryCalculator;
use math_mastery::recommendation::PathRecommender;
use math_mastery::report::ReportGenerator;
use math_mastery::types::{AnswerRecord, KnowledgePoint, StudentMastery};
use math_mastery::warning::WarningAnalyzer;
use std::collections::HashMap;
use std::sync::Mutex;

#[derive(Parser)]
#[command(name = "math_mastery")]
#[command(about = "高一数学知识点掌握度评估工具", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Report {
        #[arg(short, long)]
        knowledge: String,
        #[arg(short, long)]
        answers: String,
        #[arg(short, long, default_value = "report.html")]
        output: String,
        #[arg(short, long)]
        class: Option<String>,
    },
    Serve {
        #[arg(short, long, default_value = "8080")]
        port: u16,
        #[arg(short, long)]
        knowledge: Option<String>,
        #[arg(short, long)]
        answers: Option<String>,
    },
}

struct AppState {
    knowledge_graph: Mutex<KnowledgeGraph>,
    answer_store: Mutex<AnswerRecordStore>,
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::init();

    let cli = Cli::parse();

    match cli.command {
        Commands::Report {
            knowledge,
            answers,
            output,
            class,
        } => {
            let kg =
                load_knowledge_from_json(&knowledge).expect("加载知识点定义失败");
            let store =
                load_answer_records(&answers).expect("加载答题记录失败");

            let calculator = MasteryCalculator::new();
            let masteries = calculator.calculate_mastery(&store, &kg);

            let analyzer = WarningAnalyzer::new();
            let warnings = analyzer.find_weak_points(&masteries, &kg);

            let recommender = PathRecommender::new();
            let recommendations = recommender.recommend_for_all(&masteries, &kg);

            let generator = ReportGenerator::new(kg);

            let html = if let Some(class_id) = class {
                generator.generate_class_report(&class_id, &masteries, &warnings, &recommendations)
            } else {
                generator.generate_all_classes_report(&masteries, &warnings, &recommendations)
            };

            std::fs::write(&output, html)?;
            println!("报告已生成: {}", output);
            println!("共分析 {} 名学生", masteries.len());
            println!("薄弱知识点预警: {}", warnings.len());
            println!("学习路径推荐: {}", recommendations.len());
        }
        Commands::Serve {
            port,
            knowledge,
            answers,
        } => {
            let kg = if let Some(kpath) = knowledge {
                load_knowledge_from_json(&kpath).unwrap_or_else(|_| KnowledgeGraph::new())
            } else {
                KnowledgeGraph::new()
            };

            let store = if let Some(apath) = answers {
                load_answer_records(&apath).unwrap_or_else(|_| AnswerRecordStore::new())
            } else {
                AnswerRecordStore::new()
            };

            let state = web::Data::new(AppState {
                knowledge_graph: Mutex::new(kg),
                answer_store: Mutex::new(store),
            });

            println!("🚀 服务启动在 http://localhost:{}", port);
            println!("📊 报告页面: http://localhost:{}/report", port);

            HttpServer::new(move || {
                App::new()
                    .app_data(state.clone())
                    .route("/", web::get().to(index_handler))
                    .route("/report", web::get().to(report_handler))
                    .route("/api/knowledge", web::get().to(get_knowledge))
                    .route("/api/knowledge", web::post().to(add_knowledge))
                    .route("/api/knowledge/{id}", web::delete().to(remove_knowledge))
                    .route("/api/knowledge/merge", web::post().to(merge_knowledge))
                    .route("/api/answers", web::get().to(get_answers))
                    .route("/api/answers", web::post().to(add_answers))
                    .route("/api/mastery", web::get().to(get_mastery))
                    .route("/api/warnings", web::get().to(get_warnings))
                    .route("/api/recommendations", web::get().to(get_recommendations))
            })
            .bind(("127.0.0.1", port))?
            .run()
            .await?;
        }
    }

    Ok(())
}

async fn index_handler() -> impl Responder {
    HttpResponse::Ok().content_type("text/html; charset=utf-8").body(
        r#"<!DOCTYPE html>
<html lang="zh-CN">
<head>
<meta charset="UTF-8">
<title>高一数学知识点掌握度评估系统</title>
<style>
body { font-family: 'Microsoft YaHei', sans-serif; margin: 40px; background: #f5f7fa; }
h1 { color: #2c3e50; }
.container { max-width: 800px; margin: 0 auto; background: white; padding: 40px; border-radius: 12px; box-shadow: 0 4px 12px rgba(0,0,0,0.1); }
.btn { display: inline-block; padding: 12px 25px; background: #3498db; color: white; text-decoration: none; border-radius: 8px; margin: 10px; }
.btn:hover { background: #2980b9; }
</style>
</head>
<body>
<div class="container">
<h1>📊 高一数学知识点掌握度评估系统</h1>
<p>欢迎使用数学教研组知识点掌握度分析工具</p>
<a class="btn" href="/report">查看综合报告</a>
<a class="btn" href="/api/knowledge">知识点管理 API</a>
<a class="btn" href="/api/mastery">掌握度数据 API</a>
<a class="btn" href="/api/warnings">预警 API</a>
<a class="btn" href="/api/recommendations">推荐 API</a>
</div>
</body>
</html>"#,
    )
}

async fn report_handler(state: web::Data<AppState>) -> impl Responder {
    let kg = state.knowledge_graph.lock().unwrap();
    let store = state.answer_store.lock().unwrap();

    let calculator = MasteryCalculator::new();
    let masteries = calculator.calculate_mastery(&store, &kg);

    let analyzer = WarningAnalyzer::new();
    let warnings = analyzer.find_weak_points(&masteries, &kg);

    let recommender = PathRecommender::new();
    let recommendations = recommender.recommend_for_all(&masteries, &kg);

    let generator = ReportGenerator::new(kg.clone());
    let html = generator.generate_all_classes_report(&masteries, &warnings, &recommendations);

    HttpResponse::Ok().content_type("text/html; charset=utf-8").body(html)
}

async fn get_knowledge(state: web::Data<AppState>) -> impl Responder {
    let kg = state.knowledge_graph.lock().unwrap();
    let points: Vec<&KnowledgePoint> = kg.get_all_points();
    HttpResponse::Ok().json(points)
}

async fn add_knowledge(
    state: web::Data<AppState>,
    point: web::Json<KnowledgePoint>,
) -> impl Responder {
    let mut kg = state.knowledge_graph.lock().unwrap();
    match kg.add_point(point.into_inner()) {
        Ok(()) => HttpResponse::Ok().json(serde_json::json!({"status": "ok"})),
        Err(e) => HttpResponse::BadRequest()
            .json(serde_json::json!({"status": "error", "message": e.to_string()})),
    }
}

async fn remove_knowledge(
    state: web::Data<AppState>,
    id: web::Path<String>,
) -> impl Responder {
    let mut kg = state.knowledge_graph.lock().unwrap();
    match kg.remove_point(&id) {
        Ok(()) => HttpResponse::Ok().json(serde_json::json!({"status": "ok"})),
        Err(e) => HttpResponse::BadRequest()
            .json(serde_json::json!({"status": "error", "message": e.to_string()})),
    }
}

#[derive(serde::Deserialize)]
struct MergeRequest {
    ids: Vec<String>,
    new_id: String,
    new_name: String,
}

async fn merge_knowledge(
    state: web::Data<AppState>,
    req: web::Json<MergeRequest>,
) -> impl Responder {
    let mut kg = state.knowledge_graph.lock().unwrap();
    match kg.merge_points(req.ids.clone(), req.new_id.clone(), req.new_name.clone()) {
        Ok(()) => HttpResponse::Ok().json(serde_json::json!({"status": "ok"})),
        Err(e) => HttpResponse::BadRequest()
            .json(serde_json::json!({"status": "error", "message": e.to_string()})),
    }
}

async fn get_answers(state: web::Data<AppState>) -> impl Responder {
    let store = state.answer_store.lock().unwrap();
    HttpResponse::Ok().json(store.all_records())
}

async fn add_answers(
    state: web::Data<AppState>,
    records: web::Json<Vec<AnswerRecord>>,
) -> impl Responder {
    let mut store = state.answer_store.lock().unwrap();
    store.add_records(records.into_inner());
    HttpResponse::Ok().json(serde_json::json!({"status": "ok"}))
}

async fn get_mastery(state: web::Data<AppState>) -> impl Responder {
    let kg = state.knowledge_graph.lock().unwrap();
    let store = state.answer_store.lock().unwrap();

    let calculator = MasteryCalculator::new();
    let masteries: HashMap<String, StudentMastery> = calculator.calculate_mastery(&store, &kg);

    HttpResponse::Ok().json(masteries)
}

async fn get_warnings(state: web::Data<AppState>) -> impl Responder {
    let kg = state.knowledge_graph.lock().unwrap();
    let store = state.answer_store.lock().unwrap();

    let calculator = MasteryCalculator::new();
    let masteries = calculator.calculate_mastery(&store, &kg);

    let analyzer = WarningAnalyzer::new();
    let warnings = analyzer.find_weak_points(&masteries, &kg);

    HttpResponse::Ok().json(warnings)
}

async fn get_recommendations(state: web::Data<AppState>) -> impl Responder {
    let kg = state.knowledge_graph.lock().unwrap();
    let store = state.answer_store.lock().unwrap();

    let calculator = MasteryCalculator::new();
    let masteries = calculator.calculate_mastery(&store, &kg);

    let recommender = PathRecommender::new();
    let recommendations = recommender.recommend_for_all(&masteries, &kg);

    HttpResponse::Ok().json(recommendations)
}
