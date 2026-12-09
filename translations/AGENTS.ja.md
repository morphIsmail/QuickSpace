# QuickSpaceの開発

[English](AGENTS.en.md) · [普通话](AGENTS.cmn.md) · [हिन्दी](AGENTS.hi.md) · [Español](AGENTS.es.md) · [العربية الفصحى](AGENTS.ar.md) · [Français](AGENTS.fr.md) · [বাংলা](AGENTS.bn.md) · [Português](AGENTS.pt.md) · [Bahasa Indonesia](AGENTS.id.md) · [اردو](AGENTS.ur.md) · [Русский](AGENTS.ru.md) · [Deutsch](AGENTS.de.md) · [日本語](AGENTS.ja.md) · [Naijá](AGENTS.pcm.md) · [مصرى](AGENTS.arz.md)

[QuickSpace README](../docs/readme/README.ja.md)

1. ルート [`SPEC.md`](SPEC.ja.md) から開始し、[`docs/ROADMAP.md`](../docs/translations/ROADMAP.ja.md) で現在のステージ、[`docs/TESTING.md`](../docs/translations/TESTING.ja.md) で最新の結果を取得します。 §32 から 1 つのステージを一度に開発します。要件の大幅な変更にはユーザーの同意が必要です。 TK を変更するときは、[`docs/SPEC.md`](../docs/translations/SPEC.ja.md) でその正確なコピーを同期します。
2. ターゲット プラットフォームは、WebView2 を備えた Windows 11 x64 です。Tauri 2、安定した Rust MSVC、Vite、HTML、CSS、および Vanilla JavaScript を使用します。インストーラー、画面、ユーザー向けメッセージの15言語の翻訳を維持してください。既定の言語は英語です。リソースをローカルに提供します。統合については、まず Tauri 2 の公式ドキュメントを確認してください。
3. Rust は、保存された状態、パス、およびシステム操作を所有します。フロントエンドで、プレゼンテーション状態を残します。 Rust 側で検証を行い、入力されたコマンドを通じて操作を実行します。特定のウィンドウと操作のみに機能を追加します。 CSP とローカル コンテンツの読み込みを維持します。
4. ショートカットのみを使用して作業します。実際のディレクトリとその内容はユーザーに属します。システム API を使用して、検証済みのディレクトリを開きます。バージョン 1.1 のショートカットの場合は、選択したローカル EXE を引数なしで実行するか、カードを開くときにのみ検証済みの HTTP/HTTPS リンクをデフォルトのブラウザに渡します。安全な DOM API を介してカスタム テキストを出力します。ユーザー入力からシェルコマンドを実行しないでください。
5. 動作する機能が利用可能になったらモジュールを作成します。デモ データ、プレースホルダー ボタン、ストレージの重複は避けてください。インターフェイス スレッドの外でディスクとネットワークの操作を実行します。自動実行にはユーザーの同意が必要です。
6. アプリケーションの依存関係を `package-lock.json` と `src-tauri/Cargo.lock` に記録します。レジストリと実際のビルドを使用して、CLI、クレート、JS API、プラグインの互換性を確認します。開発ツールをインストールされたアプリケーションの要件から分離します。
7. ステップを完了する前に、その基準と [`docs/TESTING.md`](../docs/translations/TESTING.ja.md) からの適切なチェックを完了してください。 Windows でのシステム動作を確認します。完了したチェック、エラー、修正、および残りの制限に注意してください。適切な動作の変更に応じて、README、CHANGELOG、ROADMAP、およびアーキテクチャを更新します。ブロックする場合は、再現可能な手順を保存し、ステージを開いたままにしてください。
