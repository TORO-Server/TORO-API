# 認可判定の試験ベクタ

Wiki を変更してよいか (`identity::Session::can_write`) の判定は、auth・mcp・CrimeBuster と同じ規則に従います。
規則の正本は TORO-Auth の `spec/authz` (Lean の仕様と証明) で、そこから作った試験ベクタで、この API の実装と照合します。

- ベクタ: `tests/vectors/authz-shared.json` (TORO-Auth の同名のファイルの写し。手で編集しない)
- 読んで確かめる試験: `tests/authz_vectors.rs` (`cargo test --test authz_vectors`)

仕様が変わったら、TORO-Auth の `tests/vectors/authz-shared.json` をそのまま写して、試験を通してください。
試験が失敗したときは、この API の判定が仕様と食い違っています。仕様を正として直してください。詳しくは TORO-Auth の `docs/authz-spec.md`。
