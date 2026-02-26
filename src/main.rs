mod data;
mod models;

use actix_files as fs;
use actix_web::middleware::DefaultHeaders;
use actix_web::{web, App, HttpResponse, HttpServer};
use askama::Template;

use data::config::UI_CONFIG;
use data::portfolio::get_portfolio_data;

/// メインページのテンプレート
#[derive(Template)]
#[template(path = "index.html")]
#[allow(dead_code)]
struct IndexTemplate {
    // データ
    name: String,
    tagline: String,
    mission: String,
    about: String,
    projects: Vec<models::ProjectItem>,
    skills: Vec<models::SkillGroup>,
    contact: models::ContactInfo,
    specialty: &'static str,
    interest: &'static str,
    motto: &'static str,
    // UI設定
    site_title: &'static str,
    nav_items: &'static [data::config::NavItem],
    hero_prompt_user: &'static str,
    hero_prompt_role: &'static str,
    hero_prompt_mission: &'static str,
    hero_terminal_header: &'static str,
    hero_cta_label: &'static str,
    hero_cta_href: &'static str,
    projects_section_title: &'static str,
    projects_detail_label: &'static str,
    projects_close_label: &'static str,
    about_section_title: &'static str,
    skills_section_title: &'static str,
    contact_section_title: &'static str,
    contact_message: &'static str,
}

/// メインページのハンドラー
async fn index() -> HttpResponse {
    let data = get_portfolio_data();

    let template = IndexTemplate {
        name: data.name.to_string(),
        tagline: data.tagline.to_string(),
        mission: data.mission.to_string(),
        about: data.about.to_string(),
        projects: data.projects,
        skills: data.skills,
        contact: data.contact,
        specialty: data.specialty,
        interest: data.interest,
        motto: data.motto,
        site_title: UI_CONFIG.site_title,
        nav_items: UI_CONFIG.nav_items,
        hero_prompt_user: UI_CONFIG.hero_prompt_user,
        hero_prompt_role: UI_CONFIG.hero_prompt_role,
        hero_prompt_mission: UI_CONFIG.hero_prompt_mission,
        hero_terminal_header: UI_CONFIG.hero_terminal_header,
        hero_cta_label: UI_CONFIG.hero_cta_label,
        hero_cta_href: UI_CONFIG.hero_cta_href,
        projects_section_title: UI_CONFIG.projects_section_title,
        projects_detail_label: UI_CONFIG.projects_detail_label,
        projects_close_label: UI_CONFIG.projects_close_label,
        about_section_title: UI_CONFIG.about_section_title,
        skills_section_title: UI_CONFIG.skills_section_title,
        contact_section_title: UI_CONFIG.contact_section_title,
        contact_message: UI_CONFIG.contact_message,
    };

    match template.render() {
        Ok(html) => HttpResponse::Ok().content_type("text/html").body(html),
        Err(e) => {
            eprintln!("テンプレートレンダリングエラー: {}", e);
            HttpResponse::InternalServerError().body("Internal Server Error")
        }
    }
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let port: u16 = std::env::var("PORT")
        .unwrap_or_else(|_| "8080".to_string())
        .parse()
        .expect("PORT は有効な数値である必要があります");

    println!("サーバーを起動中: http://0.0.0.0:{}", port);

    HttpServer::new(|| {
        App::new()
            // セキュリティヘッダー (next.config.ts から移植)
            .wrap(
                DefaultHeaders::new()
                    .add(("X-Frame-Options", "DENY"))
                    .add(("X-Content-Type-Options", "nosniff"))
                    .add((
                        "Strict-Transport-Security",
                        "max-age=31536000; includeSubDomains",
                    ))
                    .add(("Referrer-Policy", "strict-origin-when-cross-origin"))
                    .add((
                        "Permissions-Policy",
                        "camera=(), microphone=(), geolocation=()",
                    ))
                    .add((
                        "Content-Security-Policy",
                        "default-src 'self'; \
                         script-src 'self' 'unsafe-inline'; \
                         style-src 'self' 'unsafe-inline' https://fonts.googleapis.com; \
                         img-src 'self' data: https:; \
                         font-src 'self' data: https://fonts.gstatic.com; \
                         connect-src 'self'; \
                         frame-ancestors 'none'",
                    )),
            )
            // メインページ
            .route("/", web::get().to(index))
            // 静的ファイル配信
            .service(fs::Files::new("/static", "static"))
    })
    .bind(("0.0.0.0", port))?
    .run()
    .await
}
