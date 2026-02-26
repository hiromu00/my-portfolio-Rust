use serde::Serialize;

/// プロジェクトの1項目
#[derive(Debug, Clone, Serialize)]
pub struct ProjectItem {
    pub title: &'static str,
    pub description: &'static str,
    pub emoji: &'static str,
    pub long_description: Option<&'static str>,
    pub challenge: Option<&'static str>,
    pub solution: Option<&'static str>,
    pub technologies: Vec<&'static str>,
    pub github_url: Option<&'static str>,
    pub demo_url: Option<&'static str>,
}

/// スキルカテゴリとその項目
#[derive(Debug, Clone, Serialize)]
pub struct SkillGroup {
    pub category: &'static str,
    pub items: Vec<&'static str>,
}

/// 連絡先情報
#[derive(Debug, Clone, Serialize)]
pub struct ContactInfo {
    pub email: &'static str,
    pub github_url: &'static str,
}

/// ポートフォリオ全体のデータ構造
#[derive(Debug, Clone, Serialize)]
pub struct PortfolioData {
    pub name: &'static str,
    pub tagline: &'static str,
    pub mission: &'static str,
    pub about: &'static str,
    pub specialty: &'static str,
    pub interest: &'static str,
    pub motto: &'static str,
    pub projects: Vec<ProjectItem>,
    pub skills: Vec<SkillGroup>,
    pub contact: ContactInfo,
}
