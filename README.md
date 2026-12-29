# wasm2blood

WebAssemblyモジュールを、[Blood](https://blood-lang.org)のソースパッケージに変換します。C/C++/RustのライブラリをWASMにしておけば、FFIなしでBloodから使えます。生成されるパッケージは`caps: []`で、ファイル、ネットワーク、時計には触れません。

> 開発中です。対応範囲は「[対応状況](#対応状況)」を見てください。

## 性能

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../kpi/comparison-dark.svg">
  <img alt="ワークロードごとの、wasm2goの-pureモードに対する実行時間、ピークメモリ、命令数の比" src="../kpi/comparison-light.svg">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../kpi/goasm-dark.svg">
  <img alt="ワークロードごとの、wasm2goの標準モードに対する実行時間、ピークメモリ、命令数の比" src="../kpi/goasm-light.svg">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../kpi/progress-dark.svg">
  <img alt="最初のコミットから最新のコミットまでの、wasm2goに対する比の推移" src="../kpi/progress-light.svg">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../kpi/wavm-dark.svg">
  <img alt="ワークロードごとの、WAVMに対する実行時間と命令数の比。ネイティブビルドの位置も示す" src="../kpi/wavm-light.svg">
</picture>

どれも`main`へのプッシュごとにGitHub Actionsが測り直します。数値の一覧は[KPI.md](../kpi/KPI.md)、グラフの元データは[history.tsv](../kpi/history.tsv)にあります（いずれも`kpi`ブランチ）。

比べている相手は、wasm2go v0.9.1の2つのモードです。`-pure`はGoのソースを出力し、標準モードは変換中にGoコンパイラを動かして、その出力をアセンブリとして書き出します。実行時の時間、ピークメモリ、命令数は、どちらに対しても7つの処理すべてで下回っています。

変換だけなら、どちらのモードの1/80以下の時間で終わります。ただしこれは、最適化をBloodのコンパイラに任せているためです。zstdを変換してからビルドし終えるまでの合計（Goの標準ライブラリはコンパイル済み）で比べると、次のようになります。

| | wasm2blood | wasm2go `-pure` | wasm2go標準 |
|---|---:|---:|---:|
| 時間 | 2.4秒 | **1.3秒** | 5.0秒 |
| ピークメモリ | 約280〜340MB | **約140MB** | 約155MB |

**合計では、`-pure`のほうが速く、メモリはどちらのモードも少なくて済みます。** これは、まだ何もビルドしていない環境での値です。Bloodは中身のないプログラムでも約240MB（2つ目以降のプロジェクトでは約145MB）を使います。残りの大半はzstdにある1つの巨大な関数の分で、WASMの関数を分割せずに変換しているためです。標準モードの時間には、変換中に2つのCPU向けにコンパイルする分（約3秒）が入っているので、生成済みのパッケージをビルドするだけなら短く済みます。

[WAVM](https://github.com/WAVM/WAVM)は、LLVMで最適化するWASMランタイムです。拡張命令を使わないWASMでは[最速という計測](https://00f.net/2026/06/23/webassembly-runtimes-2026/)があるので、目標にしています。事前にコンパイルを済ませ、実行だけを比べています。ネイティブは同じCのソースを`clang -O3`で直接ビルドしたもので、どこまで縮められるかの目安です。`zstd`だけは、Rustの`zstd`クレートに入っている公式ライブラリと比べています。大きく離れているのは、64ビット向けのビルドが一度に64ビットずつ読むのに対し、WASM版は32ビットずつ読むためと見ています。

## 使い方

```sh
cargo build --release
target/release/wasm2blood zstd.wasm -o vendor/zstd
```

出力先をBloodのワークスペースのメンバーに加え、依存として宣言します。

```blood
let i: zstd.Instance = zstd.new()
let p: i32 = zstd.malloc(mut i, 100i32)
zstd.write_bytes(mut i, p, bytes)
let view: [u8] = zstd.bytes(i, p, 100i32)      // コピーせずに読む
let copy: Vec<u8> = zstd.read_bytes(i, p, 100i32)
```

WASMのエクスポートは同じ名前の関数になります。Bloodの予約語や内部の名前と重なるものには`_`が付きます（`buf` → `buf_`）。インポートがある場合は`imports.blood`にひな形ができるので、中身を書いてください。`package.blood`と`imports.blood`は、再変換しても上書きしません。

## `malloc`の扱い

| 指定 | `malloc` | 向いている用途 |
|---|---|---|
| なし | 解放された場所を自分で再利用するarenaに置き換える | 通常はこれ |
| `--fast` | 素のbump arenaに置き換える | 下の注意を理解して使う人 |
| `--keep-malloc` | 元のまま | 比較や切り分け |

**指定なし**の場合、置き換えるのは安全だと確認できたときだけです。`malloc`、`free`、`calloc`、`realloc`をすべて特定でき、元のアロケータが他から使われていないことが条件です。満たさなければ元の`malloc`を残し、理由を表示します。関数名が消されたWASMでは、`--malloc-fns malloc=75,free=78,calloc=80,realloc=81`のように関数番号で指定できます。

### `--fast`の注意点

`--fast`は確保が最も軽い方式ですが、メモリの寿命は使う側が管理します。上のJSONの計測では指定なしとの差は数%なので、まず指定なしで試してください。次の3つを自分で確かめられる場合だけ使ってください。

1. **`free`は何もしません。** `arena_reset`を呼ぶまで、メモリは増え続けます。
2. **リセット後に古いポインタを使うと、データが壊れます。** エラーにはなりません。
3. **ライブラリが内部に持つポインタも対象です。** キャッシュなどをグローバル変数に残すライブラリでは、リセットするとそれも壊れます。

```blood
let mark: i32 = cjson.arena_mark(i)
// 1リクエスト分の処理
cjson.arena_reset(mut i, mark)
```

どのモードでも、壊れるのはそのインスタンスの線形メモリの中だけです。Blood側のメモリには影響しません。

## 仕組み

1. **読み込み** (`module.rs`、`calls.rs`): `wasmparser`で検証し、使われない関数を落とします。
2. **IRの構築** (`lower.rs`、`ir.rs`): 関数ごとに、16バイトのノードを32ビット番号で管理するbump arenaへ組み立てます。番号には寿命が付いていて、関数の外へ持ち出すとコンパイルエラーになります。
3. **出力** (`emit.rs`、`package.rs`): 関数単位で並列に変換し、できた順に書き出します。結果はスレッド数によって変わりません。Blood 0.0.26は`if`を93段までしか受け付けないので、それより深い関数は、番号の付いた区間を`match`で渡り歩く状態遷移の形に組み替えます。

線形メモリは4GiB + 16MiBの仮想メモリを予約し、スライス引数で渡します。どの32ビットアドレスに8MiBまでの定数オフセットを足しても長さに収まるので、Bloodのコンパイラが範囲チェックのほとんどを省けます。物理メモリは触れたページ分だけです。

## 対応状況

- **対応**: WebAssembly MVP（整数、浮動小数点、分岐、メモリ、間接呼び出し）、符号拡張、飽和変換、`memory.copy`、`memory.fill`
- **未対応**: SIMD、スレッド、例外、GC、参照型、複数の戻り値、テーブルの一括操作、受動的なデータセグメント、関数以外のインポート、WASI。該当する関数を挙げてエラーにします。`--allow-unsupported`を付けると、呼ばれたときに停止する関数に置き換えます。

### 公式テストの結果

WebAssembly 2.0の[公式テスト](https://github.com/WebAssembly/spec/tree/wg-2.0/test/core)からSIMDを除いた26,798項目のうち、22,941項目を実行し、すべて合格しています（`--strict`）。残りは次の理由で対象外です。

- 上の「未対応」の機能を使う項目
- 複数のモジュールを連結する項目
- テキスト形式の構文を調べる項目（変換器はバイナリだけを読みます）

指定なしでも同じテストを実行し、仕様との違いが下の「範囲外アクセス」と「NaN」の2点だけであることを確かめています。`cargo harness spec`で再現できます。

### 既知の制限

- **大きなモジュール**: 変換は10MBのWASMでも0.1秒ほどですが、Blood側の処理が重くなります。以前の版のesbuild（出力37MB）では、`blood check`に約3分半、メモリ約10GBかかりました。
- **メモリ範囲外のアクセス**: 指定なしでは、予約済みの範囲内なら、`memory.size`を超えたアクセスでも停止しません。隔離は保たれますが、WASMの仕様とは異なります。仕様どおりに停止させるには`--strict`を付けてください。その分遅くなります。
- **Linuxでの4GiB予約**: `vm.overcommit_memory`が0で、RAMとスワップの合計が4GiB未満の環境や、2に設定された環境では、予約に失敗する可能性があります。
- **NaN**: 指定なしでは、シグナリングNaNの演算結果が、仕様と違ってシグナリングのまま残ることがあります。`--strict`では仕様どおりです。

## 開発

必須条件は、**wasm2goの`-pure`と標準モードのどちらよりも速く、ピークメモリも低いこと**です。実行と変換のそれぞれで、最も悪いワークロードを基準に判定します。変換＋ビルドの合計は、上に書いた理由で記録だけにしています。1つでも外れるか、前のコミットより悪化すると、CIが失敗します。目標はその先に置き、WAVMと同じかそれより速いことです。

```sh
cargo harness setup         # 固定版のBlood、wasm2go、計測用WASMを.toolsに取得（ホームは汚しません）
cargo harness check         # 整形、lint、全テスト
cargo harness spec          # WebAssemblyの公式テスト（数分）
cargo harness measure       # KPIの計測と判定、グラフの生成
cargo harness definitions   # 各KPIの測り方
```

ビルドキャッシュは、`cargo harness`を実行するたびに大きさを調べ、`target`が2GB、Bloodのキャッシュが1GBを超えていたら自動で消します。

`check`と`measure`は重いので、普段はGitHub Actionsに任せてください。`cargo test`だけなら、`PATH`か環境変数`BLOOD`でBlood 0.0.26を指定すれば動きます。
