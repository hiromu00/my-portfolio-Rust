# my-portfolio-Rust

Rust + Actix Web で実装したポートフォリオサイトのテンプレートです。
Google Cloud Run にデプロイして利用することを想定しています。

## 🚀 技術スタック

| カテゴリ | 技術 |
|---|---|
| バックエンド | [Rust](https://www.rust-lang.org/) / [Actix Web 4](https://actix.rs/) |
| テンプレートエンジン | [Askama 0.13](https://djc.github.io/askama/) |
| スタイリング | Vanilla CSS（レスポンシブ対応） |
| デプロイ | Google Cloud Run |
| コンテナ | Docker（マルチステージビルド） |
| 開発環境 | Dev Container（VS Code）|

## 📁 ディレクトリ構成

```
my-portfolio-Rust/
├── src/
│   ├── main.rs           # サーバー起動・ルーティング
│   ├── models.rs         # データモデル定義
│   └── data/
│       ├── mod.rs
│       ├── config.rs     # UI設定（セクションタイトル等）
│       └── portfolio.rs  # ポートフォリオデータ（名前・スキル・プロジェクト等）
├── templates/
│   └── index.html        # Askama HTMLテンプレート
├── static/
│   └── css/
│       └── style.css     # スタイルシート
├── .devcontainer/        # Dev Container設定
├── Dockerfile            # マルチステージビルド定義
└── Cargo.toml
```

## 🛠️ カスタマイズ方法

1. **個人情報の設定**
   `src/data/portfolio.rs` を編集して、名前・自己紹介・プロジェクトリスト・スキル・連絡先を設定します。

2. **UI文言の設定**
   `src/data/config.rs` を編集して、サイトタイトルやセクションタイトルを変更します。

## 🔧 ローカルでの開発

### 前提条件

- [Docker](https://www.docker.com/) または Rust（1.85+）が必要です。

### Dev Container を使った起動（推奨）

```bash
# VS Code でプロジェクトを開き、「Reopen in Container」を選択
# コンテナ内でサーバーを起動
cargo run
# → http://localhost:8080 でアクセス可能
```

### Dockerで直接起動

```bash
# イメージをビルド
docker build -t my-portfolio-rust .

# コンテナを起動
docker run -p 8080:8080 my-portfolio-rust
# → http://localhost:8080 でアクセス可能
```

## ☁️ Cloud Run へのデプロイ

```bash
# 変数を設定
PROJECT_ID="your-gcp-project-id"
SERVICE_NAME="my-portfolio-rust"
REGION="asia-northeast1"

# Cloud Build でビルド & Cloud Run にデプロイ
gcloud run deploy ${SERVICE_NAME} \
  --source . \
  --project ${PROJECT_ID} \
  --region ${REGION} \
  --platform managed \
  --allow-unauthenticated
```

## 📄 ライセンス

[MIT License](./LICENSE)
