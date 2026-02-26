/// UI設定 — config.ts に相当
/// テンプレートで直接参照するため、構造体として定義

/// ナビゲーション項目
pub struct NavItem {
    pub label: &'static str,
    pub href: &'static str,
}

/// サイト共通の UI 設定
pub struct UiConfig {
    pub site_title: &'static str,
    pub nav_items: &'static [NavItem],
    pub hero_prompt_user: &'static str,
    pub hero_prompt_role: &'static str,
    pub hero_prompt_mission: &'static str,
    pub hero_terminal_header: &'static str,
    pub hero_cta_label: &'static str,
    pub hero_cta_href: &'static str,
    pub projects_section_title: &'static str,
    pub projects_detail_label: &'static str,
    pub projects_close_label: &'static str,
    pub about_section_title: &'static str,
    pub skills_section_title: &'static str,
    pub contact_section_title: &'static str,
    pub contact_message: &'static str,
}

/// グローバル UI 設定定数
pub const UI_CONFIG: UiConfig = UiConfig {
    site_title: "Your Name | ポートフォリオ",
    nav_items: &[
        NavItem { label: "ホーム", href: "#hero" },
        NavItem { label: "プロジェクト", href: "#projects" },
        NavItem { label: "自己紹介", href: "#about" },
        NavItem { label: "スキル", href: "#skills" },
        NavItem { label: "連絡先", href: "#contact" },
    ],
    hero_prompt_user: "Name:",
    hero_prompt_role: "Role:",
    hero_prompt_mission: "Mission:",
    hero_terminal_header: "Profile",
    hero_cta_label: "プロジェクトを見る →",
    hero_cta_href: "#projects",
    projects_section_title: "Projects",
    projects_detail_label: "詳細を見る",
    projects_close_label: "閉じる",
    about_section_title: "About Me",
    skills_section_title: "Skills",
    contact_section_title: "Contact",
    contact_message: "技術的なディスカッションや、新しいチャレンジの機会についてなど、ぜひお気軽にご連絡ください。",
};
