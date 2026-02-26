use crate::models::{ContactInfo, PortfolioData, ProjectItem, SkillGroup};

/// ポートフォリオの全データを返す
pub fn get_portfolio_data() -> PortfolioData {
    PortfolioData {
        name: "Your Name",
        tagline: "Backend Engineer",
        mission: "Provide value to business and users by solving problems with technology. \
            Experienced in full-stack development and cloud infrastructure. \
            Always pursuing modern and highly productive development processes.",
        about: "I have experience in designing, developing, and operating backend systems in various domains. \
            I also have expertise in cloud-native architecture design. \
            I continue to expand my technical breadth with a hands-on approach.",
        specialty: "バックエンド設計・構築",
        interest: "AI / クラウドインフラ",
        motto: "動くものを作ること",
        projects: vec![
            ProjectItem {
                title: "Dummy Project 1",
                emoji: "🤖",
                description: "Description of the first dummy project",
                long_description: Some(
                    "This is a detailed description of the first dummy project. \
                    It automatically collects and summarizes information. \
                    Built with a full-stack architecture.",
                ),
                challenge: Some(
                    "スクレイピング対象サイトの構造が多様で、汎用的なデータ抽出を行う必要がありました。\
                    また、API のレート制限とコスト管理も課題でした。",
                ),
                solution: Some(
                    "Crawl4AI のセレクタを柔軟に設定可能にし、バッチ処理でAPI呼び出しを最適化。\
                    Docker 化により環境差異もなくし、安定した運用を実現しました。",
                ),
                technologies: vec!["Python", "Next.js", "Gemini API", "Crawl4AI", "Docker", "GCP"],
                github_url: Some("https://github.com/yourusername/ai-info-dashboard"),
                demo_url: None,
            },
            ProjectItem {
                title: "Dummy Project 2",
                emoji: "📋",
                description: "A task management application with CRUD operations",
                long_description: Some(
                    "A simple and practical task management application. \
                    Includes features like real-time search and filtering. \
                    A practical project for component design and state management.",
                ),
                challenge: Some(
                    "状態管理が複雑になりやすいタスクアプリで、シンプルなアーキテクチャを維持すること。",
                ),
                solution: Some(
                    "カスタムフックで状態ロジックを分離し、コンポーネントの責務を明確に分割しました。",
                ),
                technologies: vec!["React", "TypeScript", "CSS"],
                github_url: Some("https://github.com/yourusername/TodoApp"),
                demo_url: None,
            },
            ProjectItem {
                title: "Dummy Project 3",
                emoji: "🃏",
                description: "A simple flashcard application built without external libraries",
                long_description: Some(
                    "A flashcard application built with only HTML, CSS, and JavaScript. \
                    Includes card flip animations, navigation, and shuffle features. \
                    Characterized by its simplicity, requiring no build tools.",
                ),
                challenge: Some(
                    "フレームワークに頼らず、素の JavaScript だけでインタラクティブな UI を実現すること。",
                ),
                solution: Some(
                    "CSS トランジションを活用したフリップアニメーションと、\
                    DOM 操作によるステート管理を実装しました。",
                ),
                technologies: vec!["HTML", "CSS", "JavaScript"],
                github_url: Some("https://github.com/yourusername/simple-flashcard-app"),
                demo_url: None,
            },
            ProjectItem {
                title: "Dummy Project 4",
                emoji: "🎮",
                description: "A simple card game application",
                long_description: None,
                challenge: None,
                solution: None,
                technologies: vec!["JavaScript", "HTML", "CSS"],
                github_url: Some("https://github.com/yourusername/DummyProject4"),
                demo_url: None,
            },
            ProjectItem {
                title: "Dummy Project 5",
                emoji: "⚫",
                description: "A competitive board game application",
                long_description: None,
                challenge: None,
                solution: None,
                technologies: vec!["JavaScript", "HTML", "CSS"],
                github_url: Some("https://github.com/yourusername/DummyProject5"),
                demo_url: None,
            },
            ProjectItem {
                title: "Dummy Project 6",
                emoji: "📱",
                description: "A health management mobile application",
                long_description: None,
                challenge: None,
                solution: None,
                technologies: vec!["Android"],
                github_url: Some("https://github.com/yourusername/DummyProject6"),
                demo_url: None,
            },
        ],
        skills: vec![
            SkillGroup {
                category: "バックエンド開発",
                items: vec!["Java", "Spring Boot", "Python", "Golang", "SQL", "Shell Script"],
            },
            SkillGroup {
                category: "フロントエンド開発",
                items: vec!["TypeScript", "React", "Next.js", "HTML", "CSS"],
            },
            SkillGroup {
                category: "クラウド・インフラ",
                items: vec![
                    "Google Cloud Platform",
                    "Cloud Run",
                    "Cloud Build",
                    "Docker",
                    "Kubernetes",
                    "Terraform",
                ],
            },
            SkillGroup {
                category: "データ・DB",
                items: vec!["BigQuery", "PostgreSQL", "Data Warehouse", "Airflow"],
            },
            SkillGroup {
                category: "ツール・プラクティス",
                items: vec!["Git", "Linux", "テスト設計", "CI/CD", "コードレビュー"],
            },
        ],
        contact: ContactInfo {
            email: "your.email@example.com",
            github_url: "https://github.com/yourusername",
        },
    }
}
