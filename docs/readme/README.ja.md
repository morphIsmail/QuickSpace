# QuickSpace

[English](README.en.md) · [普通话](README.cmn.md) · [हिन्दी](README.hi.md) · [Español](README.es.md) · [العربية الفصحى](README.ar.md) · [Français](README.fr.md) · [বাংলা](README.bn.md) · [Português](README.pt.md) · [Bahasa Indonesia](README.id.md) · [اردو](README.ur.md) · [Русский](README.ru.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [Naijá](README.pcm.md) · [مصرى](README.arz.md)

QuickSpace は、Windows 11 x64 でよく使うフォルダー、アプリ、ウェブサイトをひとつのウィンドウから開けるランチャーです。

- `Ctrl+Alt+Space` で呼び出し、名前、パス、カテゴリーからショートカットを検索できます。
- ショートカットを作業別にまとめ、色やアイコンを付けると、目的のカードがひと目で見つかります。

![最初のフォルダーを追加するボタンがある空の QuickSpace ウィンドウ](../screenshots/demo-1.jpg)

![カテゴリーと4枚のショートカットカードを表示した QuickSpace](../screenshots/demo-2.jpg)

README 最終更新日：2026年12月9日

## Windows 11 x64 へのインストール

1. [QuickSpace_1.2.0_x64-setup.exe](../../src-tauri/target/release/bundle/nsis/QuickSpace_1.2.0_x64-setup.exe) を実行します。ウィザードが現在のユーザー用にアプリをインストールします。Microsoft Edge WebView2 Runtime のオフラインインストーラーが付属します。QuickSpace にはデジタル署名がありません。インストーラーの最初の画面で15言語から選べます。既定は英語です。インストール後も設定から言語を変更できます。
2. スタートメニューから QuickSpace を開き、初回画面で Windows と同時に起動するかを選びます。「フォルダーを追加」でディレクトリを選んでカードを保存します。次回は `Ctrl+Alt+Space` で呼び出せます。
3. アンインストールするには、通知領域のメニューで「終了」を選び、「設定 → アプリ → インストールされているアプリ → QuickSpace → アンインストール」を開きます。ユーザーデータを削除するかは別に選べます。コレクションを移行する場合は、先に JSON をエクスポートしてください。

## ローカルデータ

初回起動時に `%LOCALAPPDATA%\app.quickspace.launcher\config.json` に空の設定が作成されます。同じ場所の `config.backup.json` には変更前の最後の正常な状態が保存されます。設定ファイルが破損している場合、元のバイト列を `config.corrupt-<UUID>.json` に保存してから正常なコピーを復元します。有効なバックアップがない場合やスキーマのバージョンが未対応の場合はエラーを表示します。

## ランチャーの使い方

フォルダーやショートカットの登録画面では、一覧からアイコンを、24色の見本から色を選べます。カテゴリーにも同じ色を使えます。以前設定した独自の色を名前の変更後も残すには、色見本を選ばずに保存してください。

「フォルダーを追加」の隣にある「ショートカットを追加」でプログラムのパスやウェブサイトを登録できます。「EXE を選択…」を押すか、`https://` または `http://` で始まるリンクを入力し、名前を付けて保存します。カードをクリックするとプログラムが起動するか、既定のブラウザーでサイトが開きます。

- 初期状態では「お気に入り」と「最近使った項目」タブは非表示です。「設定 → データ」で「お気に入りタブを表示」を有効にすると、右クリックメニューで登録したカードを確認できます。「開いた履歴を保存」は独立した設定で、最近開いたショートカット10件を表示します。タブを隠しても登録や履歴は保持されます。履歴を消去する専用ボタンもあります。
- 歯車ボタンまたは `Ctrl+,` からカードの表示形式を選べます。リスト表示ではフルパスが、コンパクト表示ではアイコンの横に名前が表示されます。選択は再起動後も保持されます。アクセスできないフォルダーには「利用不可」と表示されます。
- `Ctrl+F` で検索欄へ移動し、`Ctrl+N` で追加画面を開きます。`Ctrl+1` から `Ctrl+9` で左から順にタブを選べます。検索欄で ↓ を押すと結果を選択できます。矢印キーでカード間を移動し、Enter で開き、Tab で次の操作項目に移ります。
- 上部の「カテゴリーを管理」から名前と色を設定・変更できます。左のハンドルをドラッグすると順序を変更できます。カテゴリーを削除してもカードは「すべて」に残ります。
- 「フォルダーを追加」を押し、パスを貼り付けるか「フォルダーを選択…」を押します。エクスプローラーからフォルダーを直接ドラッグすることもできます。名前、カテゴリー、アイコン、色を確認して保存します。重複するパスやアクセスできないパスでは追加の確認が必要です。
- カードをクリックするとフォルダーが開きます。右クリックでパスのコピー、編集、カテゴリーの移動、ショートカットの削除ができます。ディスク上のフォルダーの中身は保持されます。
- カードをドラッグすると新しい順序が保存されます。カテゴリータブではそのカテゴリー内のカードだけが並び替わります。検索後に並べ替えるには、先に検索欄を空にします。
- `Ctrl+Alt+Space` を押すか、通知領域の QuickSpace アイコンをクリックすると、ウィンドウの表示・非表示が切り替わります。Windows によってはアイコンが隠れている場合があります。
- Windows がキーの組み合わせを登録できない場合は、画面下部の「キーの組み合わせを変更」を押します。設定で `Ctrl+Alt+F8` などを指定するか、`Ctrl+Alt+Space` に戻せます。有効な設定は次回起動時にも引き継がれます。
- 矢印ボタン、Esc、ウィンドウを閉じる操作はいずれもウィンドウを隠します。EXE をもう一度起動すると実行中のウィンドウが表示されます。終了するには通知領域のアイコンの右クリックメニューで「終了」を選びます。

## 設定とデータ移行

初回起動時に Windows との同時起動を設定できます。以後は「全般」または通知領域のメニューで変更できます。非表示での起動を有効にすると、2回目以降は通知領域にアイコンだけが表示されます。キー操作、アイコン、または EXE の再実行でウィンドウを開けます。

「外観」ではテーマ、カードの表示形式、幅、最大高さ、位置、背景の不透明度を設定します。「全般」ではウィンドウの非表示、タブの復元、ショートカット削除時の確認も設定できます。

「データ」では JSON のエクスポート、設定フォルダーの表示、ファイルのインポート、設定のリセットができます。インポートの確定前にファイルを検証し、バックアップを作成して、カテゴリー数、ショートカット数、適用後の自動起動設定を表示します。設定をリセットしてもコレクションと履歴は残ります。

「設定 → データ」で「コレクションを消去…」を選び、確認します。QuickSpace は設定フォルダーの `exports` サブフォルダーに完全な JSON を保存してから、カードとカテゴリーを削除します。エクスポートが失敗した場合、コレクションは保持されます。「JSON をインポート…」で復元できます。

## 開発環境の準備

1. npm 付きの Node.js 24 LTS、または `package.json` の `engines.node` を満たすバージョンをインストールします。ビルドに使うターミナルで `node --version` を実行してください。
2. Microsoft C++ Build Tools に「C++ によるデスクトップ開発」、MSVC x64/x86、Windows SDK を含めてインストールします。Microsoft Edge WebView2 Runtime も確認します。
3. rustup で Rust 1.94 以降の安定版をインストールし、`stable-x86_64-pc-windows-msvc` を選びます。PowerShell で `rustc -Vv` と `cargo -V` が実行できることを確認します。[Tauri の Windows 向け前提条件](https://v2.tauri.app/start/prerequisites/)。
4. プロジェクトのルートで依存パッケージをインストールし、環境を確認します。

```powershell
npm.cmd ci
npm.cmd run tauri -- info
```

ツールやパッケージの初回ダウンロードにはインターネット接続が必要です。画面とアイコンはアプリに同梱されています。

## 開発モードでの起動

```powershell
npm.cmd run tauri -- dev
```

Tauri が `127.0.0.1:1420` で Vite を起動し、ネイティブウィンドウを開きます。ポートが使用中なら先に解放してください。HTML と CSS のみを編集する場合は `npm.cmd run dev` を実行し、表示されたローカルアドレスを開けます。IPC によるバージョンの取得はアプリ内で利用できます。

## ビルド

```powershell
npm.cmd run build
npm.cmd run tauri -- build --no-bundle
```

最初のコマンドは `dist/` へのフロントエンドのビルドを確認します。次のコマンドはリソースを埋め込み、x64 MSVC で `src-tauri/target/release/quickspace.exe` を生成します。EXE の実行には Windows 11 x64 と WebView2 があれば十分です。

`npm.cmd run tauri -- build --bundles nsis` でインストーラーを作成します。初回は Tauri が NSIS と WebView2 のオフラインパッケージをダウンロードします。出力先は `src-tauri/target/release/bundle/nsis/` です。[Tauri の Windows 配布ガイド](https://v2.tauri.app/distribute/windows-installer/)。

<a id="support"></a>

## 作者への支援

QuickSpace が作業時間の短縮に役立ったら、任意の寄付で開発を支援できます。ご支援ありがとうございます。

USDT を送金する際は、ウォレットで受取アドレスと同じ行に記載されたネットワークを選んでください。

| 通貨 | ネットワーク | 受取アドレス |
|---|---|---|
| USDT | TON | `UQAPT3mmPg193faFVScymcMPNTx5CLhYv63y1b8TnhgLQe54` |
| USDT | Tron (TRC-20) | `TRTkLwjxXET66bApx7ncnsBqMDtgvsR3Eh` |
| USDT | Ethereum (ERC-20) | `0xbC3C33CeA120F0Cb181fB4700C88a79e8aAA8BD9` |
| USDT | Solana | `AnySNuzgcweAEnkvpZTwrbJVh1h1xArejkpPotefeS9F` |
| BTC | Bitcoin | `bc1qq4lfzz2ndj642l4q5rmcxx6cs6f8vkpfv3upcy` |

## ドキュメント

QuickSpace は MIT ライセンスで配布されています。商用を含め、使用、変更、再配布が可能です。複製物やソフトウェアの重要な部分を配布する際は、著作権表示とライセンス文を保持してください。第三者のコンポーネントには各権利者の条件が適用されます。[QuickSpace のライセンス全文](../../LICENSE.txt)。

- [プロジェクト仕様書](../../translations/SPEC.ja.md)と[ドキュメント内の写し](../translations/SPEC.ja.md)。
- [アーキテクチャと責務の分担](../translations/ARCHITECTURE.ja.md)。
- [開発段階、タスク、受け入れ基準](../translations/ROADMAP.ja.md)。
- [テストシナリオ、環境、実施結果](../translations/TESTING.ja.md)。
- [変更履歴](../../translations/CHANGELOG.ja.md)と[開発手順](../../translations/AGENTS.ja.md)。
