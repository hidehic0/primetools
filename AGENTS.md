# AGENTS.md
このソフトウェアの目的
n以下の素数の数え上げや、n以下の素数一覧を取得できるCLIツール

## ファイル構成
src/
  main.rs
  internal/
    get_primes.rs
  cmd/

### ファイルの内容

- src/main.rs
コマンドの定義をする
clapのderive機能を使う

- src/internal/get_primes.rs
N以下の素数を取得する関数を用意する

- src/cmd/
サブコマンドごとにファイル一つを作る

## Rules

- テストは書こう
- 指示されていない機能追加はしないこと
