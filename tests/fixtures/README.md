# テスト用データ

| ファイル | 出どころ | ライセンス |
|---|---|---|
| `hash_*.wasm` | npm `hash-wasm` 4.13.0 | `LICENSE.hash-wasm` |
| `zstd.wasm` | npm `zstddec` 0.3.4 | `LICENSE.zstddec` |
| `cjson.wasm` | `src/cJSON.c`（1.7.18）と`src/cjson_app.c` | `LICENSE.cJSON` |
| `heap_stress.wasm` | `src/heap_stress.c` | このリポジトリ |
| `words.zst`、`records.json` | 乱数から生成 | このリポジトリ |

自前のWASMはwasi-sdk 35で作りました。

```sh
clang --target=wasm32-wasip1 -O3 -mexec-model=reactor -Wl,--strip-debug -o cjson.wasm src/cjson_app.c src/cJSON.c
clang --target=wasm32-wasip1 -O3 -mexec-model=reactor -Wl,--strip-debug -o heap_stress.wasm src/heap_stress.c
```

`src/hash-wasm/`は`hash_*.wasm`の元になったCのソース（4.13.0、無変更）です。ネイティブ版の速さを測るために使います。

期待値は、変換結果とは別の実装で求めました。ハッシュはPythonの`hashlib`、`zlib`とNode.js（V8）、zstdは`zstd`コマンド、cJSONは同じソースのネイティブ版です。
