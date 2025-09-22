# tdd-handson

テスト駆動開発（TDD）の練習プロジェクトです。複数のプログラミング言語で同じ例を実装しています。

## テスト実行方法

### Java

#### コマンドラインでの実行

```bash
# by_javaディレクトリに移動
cd by_java

# moneyディレクトリ内のファイルをコンパイル
cd money
javac *.java
cd ..  # パッケージのルートディレクトリに戻る

# パッケージのルートディレクトリからテスト実行
java money.MoneyTest
```

注意: Javaでは、パッケージ構造に従って適切なディレクトリから実行することが重要です。`money.MoneyTest`を実行するには、パッケージのルートディレクトリ（`by_java`）から実行する必要があります。

#### VSCode + JUnitでの実行（推奨）
[Java素人がVSCodeで『テスト駆動開発』のためにJavaとJUnitの実行環境を構築](https://zenn.dev/zurukumo/articles/d8d49e2d690998)

### Python

```bash
# プロジェクトディレクトリに移動
cd by_python/money

# テスト実行
python -m unittest test_money.py
```

### Rust

```bash
# プロジェクトディレクトリに移動
cd by_rust/money

# テスト実行
cargo test
```

### Go

```bash
# プロジェクトディレクトリに移動
cd by_go/money

# テスト実行
go test
```

## プロジェクト構造

各言語でのプロジェクト構造は以下の通りです：

- `by_java/`: Javaによる実装
- `by_python/`: Pythonによる実装
- `by_rust/`: Rustによる実装
- `by_go/`: Goによる実装

各ディレクトリ内にはそれぞれの言語の慣習に従ったテストコードと実装コードがあります。