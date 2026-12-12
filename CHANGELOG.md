# Changelog
## [0.10.1] - 2026-12-12

### Fixed
- **`time` / `time/clf` / `time/rfc3339` / `time/rfc2822` 解析后不再丢弃偏移**（wp-labs/warp-parse#383）。
  `[27/Nov/2026:14:04:00 +0800]` 与 `... +0000` 解析出同一墙钟、不同偏移，
  后续 `Time::to_ts*` 可得到相差 8 小时的瞬间；`time/timestamp` 落成 `+00:00`。
- RFC 2822 的规范缩写按 RFC 2822 §4.3 折算为数字偏移（`GMT`/`UT` → `+00:00`，`EST`/`CDT` → `-05:00` 等）；
  其他缩写（如作为中国时间的 `CST`）不猜，保持无偏移。
- 通用 `time:` 分支现在会消费完整的 `±HH:MM` / `±HHMM`，不再只吃 `+08` 留下 `:00`。

### Changed
- 需要 `wp-model-core >= 0.10.3`（`DateTimeValue` 带可选偏移）。
- 偏移一律按字面量保存：RFC 3339 的 `-00:00`（语义上表示「偏移未知」）也落成 `+00:00`；
  「偏移未知」只由原文没有偏移表达（`offset = None`）。

## [0.10.0] - 2026-12-07

### Added
- **WPL `obj` 类型与整对象捕获**：`json(obj@metric, ...)` / `exact_json(obj@metric, ...)` 可以把指定路径整体收成一个 `Obj` 字段，不再展平成 `metric/<key>`；对象内部未声明的键会原样保留。`obj` 也可作为独立类型解析 JSON 对象，并可用于 `array/obj`。

### Fixed
- JSON 对象 / 对象数组里的字符串值不再被 `trim`，首尾空格与转义行为与展平路径保持一致。

## [0.9.1] - 2026-11-14

### Fixed
- **`gen_pkg_id()` 跨机器重复**：历史实现是「秒级时间前缀 + 进程内计数器」，两台机器在同一秒启动时会生成完全相同的 ID 序列，导致解析/回放链路写出的 `wp_event_id` 重复（如 MySQL 主键冲突）。现在直接复用 `wp_model_core::event_id::next_wp_event_id()` 的确定性布局 `秒(32) | 实例号(10) | 每秒计数器(22)`，跨实例靠 `WP_INS_ID`（编号从 `100` 起）隔离。
- 不再裁掉 pkg id 的最高位：布局保证 2038 年以前都落在 `i64` 正区间内，裁位会在越界后静默改变取值、反而制造重复。

### Requirements
- 需要 `wp-model-core >= 0.10.2`（提供确定性 `wp_event_id` 布局与 `WP_INS_ID`）。

## [0.9.0] - 2026-11-08

### Added
- **WPL `xml(...)` 结构化类型**：像 `json(...)` 一样把 XML 文档解析成字段。元素按**路径**匹配（`chars@url`、`chars@packet/sip`），与元素在文档中的顺序无关；缺失元素静默跳过，未声明元素自动按 `chars` 输出（用 `_@key` 丢弃）；文本实体（`&lt;` / `&amp;` / `&#xNN;`）自动解码，命名空间前缀被忽略，重复同名元素按 `path/[i]` 展开。不写子字段时（`(xml)`）输出全部叶子元素。
- 支持 **JSON 内嵌 XML** 的常见形态（如深信服探针的 `result` 字段）：`chars@result | json_unescape() | (xml(chars@url:res_url, digit@status_code))`。

### Changed
- 新增依赖 `quick-xml` 0.41（XML 词法解析）。

### Fixed
- **分隔符模式的保留标记在 `*` 开头时不生效**：`{*(key=)}` / `{*(<url>)}` 这类「星号 + 保留段」模式只在当前位置匹配保留段，不会向前搜索（`{*\s(key=)}` 因为 `\s` 参与了搜索而碰巧可用，纯保留模式 `{(abc)}` 也是正常的）。现在星号展开会把保留段一起纳入搜索，与文档（“消费到 `key=` 之前，保留 `key=`”）保持一致。
- 修正 `docs/*/08-sep-pattern.md` 实战示例：字段命名需写在模式之前（`chars:name{...}`），并修正组级模式分隔符的错误说明（组级只支持 `\...`）。

## [0.8.2] - 2026-10-21

### Added
- **`WplEvaluator::proc_ref_progress`**: Same contract as `proc_ref`, but also returns a `ParseProgress` describing how far the attempt got — `consumed` (residue offset on success, failure depth on error) and `total` (the input length that rule actually parsed, i.e. after its `preorder` pipes). A pipe failing in the `preorder` stage reports `ParseProgress::default()`, since no field was parsed. `proc_ref` now delegates to it, so existing callers are unaffected.
- **`ParseProgress::is_deeper_than`**: Ranks attempts by **ratio** (`consumed / total`), not by absolute byte offset, because different rules can carry different `preorder` pipes (`|decode/base64|` shrinks the input) and therefore parse inputs of unrelated lengths. Implemented with integer cross-multiplication, and falls back to a consumed-bytes comparison when either side is empty.

  This lets multi-rule drivers rank candidates by how far they actually got. `wp-motor`'s `MultiParser` uses it to attribute a parse `Miss` to the rule that parsed furthest instead of the last rule that errored (which, with `#[late]`, is the catch-all fallback).

## [0.8.1] - 2026-10-20

### ⚠️ BREAKING CHANGES
- **`AnnFun` / `AnnEnum` shape change**: `AnnFun` gains a public `late` field and `AnnEnum` gains a `Late` variant. Downstream code that builds `AnnFun` with a struct literal or exhaustively matches `AnnEnum` must be updated.

### Added
- **`late` annotation**: Add a rule-level flag annotation `#[late]` declaring that a rule still participates in `parse_event` auto-matching but is always tried **after** ordinary rules. Hit-count optimization only reorders within a tier, so a catch-all rule can no longer be promoted ahead of more specific rules. Added `AnnEnum::Late` / `AnnFun.late` (merge takes the union, so a package-level `#[late]` is inherited by every rule), a bare `late` parser branch, and `DebugFormat` rendering. The flag is metadata consumed by the motor assembly/ordering layer, not an executable `AnnotationFunc`.

### Fixed
- **Annotation formatting dropped sibling items**: `DebugFormat for AnnFun` returned early when a rule had exactly one `tag`, silently omitting `copy_raw` / `copy_event_parse` / `no_match` / `late`; with zero tags it emitted the invalid `#[tag, ...]`. It now emits `#[` plus only the present items, comma-separated, and round-trips through the parser.

### Docs
- Document the `late` annotation in `04-language-reference`, both `06-grammar-reference` EBNF sections, and `wpl-rule-check`'s language reference.

## [0.8.0] - 2026-10-12

### Changed
- **依赖 `wp-specs` 0.12 → 0.13**：随 `wp-specs` 0.13（其公开 `ParamMap` 升级到 `wp-connector-api` 0.14），消除依赖图中重复的 `wp-connector-api`。消费方须一同升级。

## [0.7.0] - 2026-10-12

### Changed
- **升级到 orion-error 0.9**：`orion-error` 0.8 → 0.9（公共 API 兼容）。
- 依赖升级：`wp-parse-api` 0.12 → 0.13、`wp-error` 0.12 → 0.13、`wp-log` 0.4 → 0.5。

## [0.6.0 Unreleased]

### ⚠️ BREAKING CHANGES
- **Dependency `wp-model-core` 0.9 → 0.10**: upstream renamed the integer type — `Value::Digit` → `Value::Int`, `DataType::Digit` → `DataType::Int` (serde tag `"digit"` → `"int"`), `Field::from_digit` → `from_int`, and type alias `DigitValue` → `IntValue`. Exhaustive `match` on `Value`/`DataType` must be renamed.

### Changed
- **WPL keeps the `digit` keyword**: wp-model-core 0.10 renamed the `DataType` tag `"digit"` → `"int"`, but the WPL language keyword stays `digit` (see `docs/*/04-language-reference` and `tree-sitter-wpl`). Added `parser::wpl_field::wpl_meta_from_name` (WPL aliases `digit`/`bad_json`/`kvarr_raw` → `DataType`) and routed every WPL meta-name resolution through it (`wpl_field` parse, `generate`/`precompile`, `literal`, `parser/factory`, `protocol/array`, `protocol/keyval`, `runtime/field`, `runtime/group/order`, `ast/fld_fmt`, `ast/field/types`), so `(digit:xxx)` rules keep parsing.

### Dependencies
- Upgrade `wp-model-core` 0.9 → 0.10, `wp-data-fmt` 0.9 → 0.10, `wp-parse-api` 0.11 → 0.12, `wp-source-types` 0.2 → 0.3, `wp-error` 0.11 → 0.12, `wp-specs` 0.11 → 0.12, `base64` 0.22 → 0.23, `mockall` 0.14 → 0.15.

### Fixed
- **`ip` partial parsing with dotted IPv6 suffix**: `wp-primitives` 0.2.1 now allows `.` in the IPv6 branch (to support IPv4-mapped IPv6 such as `::ffff:192.168.1.10`), so `2001:db8::1.80` is consumed whole and rejected as an invalid IP instead of falling back to `2001:db8::1` + `.80`. Updated `test_ip_partial` accordingly.

### Docs
- Add crate/coverage badges to `README.md` (CI, crates.io, downloads, docs.rs, license, codecov).

## [0.5.1] - 2026-08-09

### Fixed
- **`time_timestamp` parses `0` as Unix epoch**: fix `time_timestamp` field type rejecting the digit `0` (the parser required fixed 10/13/16-digit lengths). `0` now parses as Unix epoch (`1970-01-01 00:00:00 UTC`); 1–9 digit integers parse as seconds; 10/13/16-digit second/millisecond/microsecond behavior is unchanged; 11–12 digit values now fail cleanly instead of partially consuming.

### Changed
- **WPL docs**: Clarify that `//` is the only single-line comment syntax (`#` conflicts with `#[...]` attribute syntax).

## [0.5.0] - 2026-08-04

### Changed
- **Dependencies**: Upgrade `wp-model-core` 0.8 → 0.9, `wp-data-fmt` 0.2 → 0.9, `wp-parse-api` 0.10 → 0.11, `wp-source-types` 0.1 → 0.2, `wp-error` 0.10 → 0.11, `wp-specs` 0.10 → 0.11.
- **WPL docs**: Align the `04-language-reference` type table with `tree-sitter-wpl`: rename `time/clf` → `time_clf`, remove the non-existent `obj` type, add `kv` and `bad_json` types, and renumber the type table; fix the matching `time/clf` examples in the English reference.
- **Grammar reference annotations**: Document the `copy_event_parse` and `no_match` annotations in the `04`/`06` grammar references.

### Added
- **Comments docs**: Document `//` single-line comments in the WPL language reference: comments are stripped by `CommentParser` preprocessing before parsing and are harmless to rule matching.

## [0.4.3] - 2026-07-31

### Changed
- **`copy_event_parse` now emits an independent record instead of merging**: `CopyEventParseAnnotation::proc` no longer `merge`s the target rule's parsed record into the current record. It returns the target's parse as a side record `(rule_name, DataRecord)`, which the engine routes independently under the target's wpl_key (e.g. `/fun/raw_event`) to its own sink. This lets a `copy_event_parse` target produce a separate output stream rather than augmenting the referencing rule's record.
- **`AnnotationFunc::proc` signature**: Return type changed from `Result<(), WparseError>` to `Result<SideRecords, WparseError>` where `SideRecords = Vec<(SmolStr, DataRecord)>`. Annotations can now emit independently-routed side records in addition to mutating the current record. `Tag`/`Copy`/`Noop` return an empty `Vec`; `CopyEventParse` returns its target record. `SideRecords` is re-exported from the crate root.

## [0.4.2] - 2026-07-31

### Added
- **`copy_event_parse` annotation**: Add a cross-rule annotation `#[copy_event_parse(rule:"<rule_name>")]` that copies the raw payload to a same-package rule's parser and merges the produced fields into the current record. The target rule is parsed only; its own annotations are not executed. `CopyEventParseAnnotation` holds an `Option<WplEvaluator>` target injected at build time by the motor layer via `rule_name`, and at runtime uses `WplEvaluator::proc_ref` to avoid cloning the payload per event. Touches `AnnEnum`/`AnnFun` variants, the `wpl_anno` parser, the `ann_func` impl, and `AnnotationType::convert` assembly.
- **`no_match` annotation**: Add a rule-level flag annotation `#[no_match]` that explicitly declares a rule does not participate in `parse_event` auto-matching. Such rules are skipped when assembling the auto-match pipeline set (their parser is still built for `copy_event_parse` target resolution), preventing designated parse rules from directly matching events and shadowing the referencing rule. Added `AnnEnum::NoMatch` / `AnnFun.no_match` (merge takes the union), a bare `no_match` parser branch, and `DebugFormat` rendering. The flag is metadata consumed by the motor assembly layer, not an executable `AnnotationFunc`.

## [0.4.1] - 2026-07-31

### Added
- **`copy_event_parse` annotation**: Add the cross-rule annotation `#[copy_event_parse(rule:"<rule_name>")]` that copies the raw payload to a same-package rule's parser and merges the produced fields into the current record. Completed with `#[no_match]` in 0.4.2.

## [0.4.0] - 2026-07-08

### Changed
- **Dependencies**: Replaced `wp-connector-api` with `wp-source-types` `0.1`; `SourceEvent` type migrated to `wp-source-types`

## [0.3.5] - 2026-06-25

### Added
- **`kvarr_raw` parser**: Add the raw KV-array parser for high-cardinality `key=value` / `key:value` logs. Undeclared values are emitted as `chars`, while explicitly declared subfields such as `kvarr_raw(digit@port)` still run deeper typed parsing.
- **Firewall parser benchmarks**: Extend the performance guard suite with `firewall_kv_pipe`, `firewall_kvarr_pipe`, and `firewall_kvarr_raw_pipe` cases for comparing firewall-style KV parsing paths.

### Changed
- **`kvarr` duplicate-key handling**: Replace the old post-parse `HashMap` duplicate scan with lazy duplicate tracking, so normal no-duplicate KV logs avoid the extra map-building cost.
- **`kvarr_raw` fast path**: Add a single-character separator fast path for unquoted raw KV segments, preserve duplicate-key indexing with borrowed key tracking, and support the first `=` or `:` as the key/value delimiter.
- **WPL docs**: Document `kvarr_raw` syntax, default `chars` behavior, explicit subfield parsing, `:` delimiter handling, and firewall-oriented performance use cases.

### Fixed
- **Duplicate key indexing**: Keep repeated `kvarr` / `kvarr_raw` keys indexed as `key[0]`, `key[1]`, ... while avoiding renaming for expanded subfields or explicitly renamed outputs.
- **`kvarr_raw` diagnostics**: Update parse-error context to say `key=value or key:value` so diagnostics match the supported delimiters.

## [0.3.4] - 2026-06-24

### Added
- **AWS parser-only benchmark**: Add `benches/aws_parse_only.rs` to measure the AWS ELB WPL/sample hot path independently from source and sink overhead.
- **Performance guard suite**: Add `benches/perf_guard.rs` and `scripts/perf-guard.sh` with `baseline`, `check`, `run`, and `report` modes for reusable parser regression checks.
- **Performance report summary**: `scripts/perf-guard.sh report` now writes a Markdown report with case count, fastest/slowest cases, baseline comparison counts, and worst/best change.

### Changed
- **Empty pipe fast path**: Skip `PipeExecutor::execute(...)` for fields without pipes, reducing per-field overhead on wide WPL rules such as AWS ELB logs.
- **Quoted `chars` dispatch**: Route `chars` parsing by input prefix so ordinary quoted values try `quot_str` directly instead of first failing through raw-string parsing.

### Fixed
- **Quoted field parse hot path**: Avoid repeated failed `quot_r_str` attempts for normal quoted AWS/nginx-style fields while preserving fallback behavior for malformed quoted input.

## [0.3.3] - 2026-05-26

### Fixed
- **UTF-8 handling in `copy_raw`**: `RawCopy` annotation function now uses `String::from_utf8_lossy()` instead of strict `std::str::from_utf8()` when converting `Bytes` and `ArcBytes` raw data to chars fields. Invalid UTF-8 byte sequences are now replaced with U+FFFD replacement characters rather than raising a parse error.

### Added
- **Invalid UTF-8 tests**: Test coverage for `RawCopy` handling of invalid UTF-8 bytes in both `Bytes` and `ArcBytes` variants.

## [0.3.2] - 2026-05-26

### Fixed
- **kvarr bracket-delimited fields**: When `<[,]>` bracket-delimited field input is empty, return empty string instead of raising a parse error. kvarr value parser now returns `Null` for empty values, and bracket-scope fields whose extracted content is empty are handled gracefully instead of failing.

### Changed
- **Dependencies**: Upgrade `wp-connector-api` 0.9 → 0.10, `wp-error` 0.9 → 0.10, `wp-log` 0.3 → 0.4, `wp-specs` 0.9 → 0.10.

### Added
- **kvarr test cases**: Additional test coverage for kvarr bracket-delimited field parsing with empty input.

## [0.3.0] - 2026-05-04

### Changed
- **orion-error 0.7 → 0.8**: Migrate error-building callsites from the removed `owe()` / `ErrorOweBase` / `UvsFrom` / `ContextRecord` / `testcase::TestAssert` APIs to the 0.8 equivalents:
  - `.owe(Reason::from_conf())` → `.source_err(Reason::core_conf(), detail)` for `io::Error` / `toml::Error` sources.
  - `.owe(Reason::from_data())` → `.source_raw_err(Reason::data_error(), detail)` for third-party `StdError` types.
  - `UvsFrom` delegating constructors (`from_conf()`, `from_data()`, `from_not_found()`) → `#[derive(OrionError)]` delegate constructors (`core_conf()`, `data_error()`, `not_found_error()`).
  - `runtime::ContextRecord` → `OperationContext::record()` / `record_field()` (now inherent methods).
  - `traits_ext::ToStructError` → `conversion::ToStructError`.
  - `testcase::TestAssert` → `dev::testing::TestAssert`.
  - `UvsReason` → `UnifiedReason`.
- **Dependencies**: Upgrade `wp-parse-api` 0.9 → 0.10; `orion-error` from crate path to crates.io `0.8` with `toml` + `serde_json` features.

## [0.2.0] - 2026-05-04

### Changed
- **Error handling**: Replace `anyhow::Result` with structured `WplCodeError` / `WplCodeResult` based on `orion-error::StructError<WplCodeReason>`, providing stable error codes and categories for all parse and runtime paths.
- **Dependencies**: Upgrade `orion-error` 0.6 → 0.7, `wp-parse-api` 0.8 → 0.9, `wp-connector-api` 0.8 → 0.9, `wp-error` 0.8 → 0.9, `wp-specs` 0.8 → 0.9, `ipnet` 2.11 → 2.12; remove `anyhow` dependency.
- **orion-error API migration**: Migrate error-building callsites from `.want()` / `.with()` to `.doing()` / `.with_context()` to match orion-error 0.7 API.

### Added
- **`WplEvaluator::proc_ref()`**: New method that borrows `&RawData` and only clones when preorder pipes are non-empty, eliminating per-rule payload clone on the multi-rule error path (~7% throughput improvement).
- **Preview truncation**: Long input truncated to 80 characters in parse-error detail messages, reducing error-string allocation cost for large payloads.
- **Multi-rule error benchmark**: New `benches/multi_rule_error.rs` comparing `proc()` vs `proc_ref()` across 5–30 failing rules, plus partial-match scenarios.
- **Performance analysis doc**: `docs/benchmark/parse-error-performance.md` with benchmark methodology, results, and baseline comparison workflow.
- **Baseline snapshot**: `docs/benchmark/baselines/v1-proc_ref/` committed for future performance regression comparison via `cargo bench -- --baseline v1-proc_ref`.

### Fixed
- **Parser refactor**: Various parser functions updated to work with the new error types and orion-error 0.7 API.

## 0.1.10 - 2026-04-16
- Merge the `bad_json` matcher fix back into the release line so valid JSON and plain text no longer get captured as `bad_json` fallback output.
- Include the field-level group-pipe fix from `0.1.8`, preserving the `take(...)`-selected field when a group parser is chained after a field pipe.
- Keep the `0.1.9` in-crate `idcard` implementation changes while carrying forward the parser behavior fixes that were missing from the published `0.1.9` package.

## [0.1.9] - 2026-04-12
- Vendor the `idcard` implementation into `wp-lang/src/idcard`, removing the external `idcard` crate dependency while preserving the existing mainland / Hong Kong / Macau / Taiwan identity-card validation and fake-data helpers used by the runtime parser.
- Keep the physical `id_card` parser behavior unchanged while switching it to the new in-crate implementation, so downstream users no longer pull the legacy `idcard` dependency graph into `wp-lang`.

## [0.1.8] - 2026-04-03
- Fix field-level group pipes so they keep using the field selected by `take(...)` instead of incorrectly falling back to the last parsed field.
- Add regression coverage for nested JSON-log parsing through `json(chars@log) | take(log) | (...)`, ensuring the second-stage group parser consumes the selected field payload.
- Preserve the existing `take(...)` plus field-pipe behavior while fixing the `take(...)` plus group-pipe execution path.

## [0.1.7] - 2026-04-01
- Fix `bad_json` so it only matches JSON-like payloads that fail strict JSON parsing, instead of incorrectly accepting valid JSON or plain text.
- Add an explicit `bad_json does not match valid json input` diagnostic detail when `bad_json` is tried against valid JSON.
- Add regression coverage for valid-JSON rejection, plain-text rejection, and the end-to-end `|json_like| -> bad_json` fallback path.

## 0.1.6 - 2026-03-31
- Add the preorder `json_like` pipe for lightweight JSON-like sniffing before full parsing, plus coverage for plain text, valid JSON, and broken JSON-like payloads.
- Teach `json(...)` to run the same lightweight JSON-like sniff internally so plain text is rejected faster without requiring an explicit `|json_like|` guard.
- Add the `bad_json` field parser alias, which preserves the original payload as a `chars` field for JSON-like inputs that fail strict JSON parsing.
- Add Criterion benchmarks comparing `json_like` and `json` on plain-text and broken JSON-like inputs.
- Update the Chinese and English WPL docs with `json_like` / `json` / `bad_json` routing guidance and end-to-end examples for valid-vs-broken JSON fallback rules.

## 0.1.4 - 2026-03-18
- Extract the reusable `wpl-check` execution pipeline into `wpl::check`, including request types, source validation, sample execution, default `rule.wpl` / `sample.txt` resolution, and high-level `run_*_request` entry points for downstream integration.
- Split the `wpl-check` binary, examples, and `wpl-rule-check` skill packaging into the companion `wpl-check` project, leaving `wp-lang` with the reusable `wpl::check` library API only.
- Add a dedicated checker implementation guide in `docs/zh/09-checker-guide.md`.
- Gate checker support behind the explicit `check` feature, leaving the default feature set empty so downstream users do not compile checker code unless they opt in.
- Fix sample target validation ordering so package rule-selection errors are reported before unrelated sample file I/O failures.

## 0.1.3 - 2026-03-15
- Improve `kvarr` parsing so pattern-separated key/value data can keep bracket-prefixed values like `command=() aaa, action=permit` without regressing array or interval payload parsing.
- Add a regression test for `kvarr{,\\s(\\S=)}` with free-text values that begin with bracketed segments.
- Refresh the Chinese WPL docs and sync the core authoring guidance to `docs/en`, fixing outdated syntax examples, invalid group forms, and stale source path references.
- Expand `tools/skills/wpl-rule-check/` into a self-contained publishable skill with bundled references, examples, and cross-model usage guides.
- Add portable skill references for non-Codex agents, including a compact WPL grammar reference and a reusable system prompt.

## 0.1.2 - 2026-03-15
- Add the `wpl-check` CLI for fast WPL validation with explicit `syntax` and `sample` subcommands.
- Make `sample` use `rule.wpl` and `sample.txt` as defaults, and support directory-based example layouts under `examples/wpl-check/`.
- Extract reusable WPL and sample payload fixtures from tests into `examples/wpl-check/` for manual verification.
- Improve `wpl-check` sample diagnostics with offset, line and column, nearby input preview, and `^` pointer rendering.
- Fix `wpl-check` path handling so explicit sample file paths are not rebased unexpectedly.
- Fix `wpl-check --auto` so annotated single-rule WPL is inferred and reported correctly.
- Reject `--rule-name` for non-package sources before reading sample input, avoiding misleading file errors.

## 0.1.0 - 2026-03-13
- Initial standalone release extracted from the `wp-motor` workspace.
- Includes the WPL AST, parser, runtime evaluator, builtins, and generation helpers.
