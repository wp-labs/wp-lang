# WPL 语言参考

本文档提供 WPL 的完整语言元素参考，用于快速查阅类型、语法和结构。

---

## 📑 文档导航

| 章节 | 说明 |
|------|------|
| [类型系统](#-类型系统) | 所有数据类型速查表 |
| [语法元素](#-语法元素) | 基本结构、字段定义、格式控制 |
| [子字段语法](#-子字段语法) | JSON、KV、XML、数组子字段 |
| [JSON-like 路由](#-json-like-路由) | `json_like`、`json`、`bad_json` 的配合方式 |
| [注解](#-注解) | tag、copy_raw、copy_event_parse、no_match、late 注解 |
| [语法速查](#-语法速查) | 常用模式快速参考 |

---

## 📋 类型系统

### 基础类型

| # | 类型 | 标识符 | 样例 | 说明 |
|---|------|--------|------|------|
| 1 | 预读符号 | `peek_symbol(xxx)` | `peek_symbol(GET)` | 预读但不消费（解析后规整为 `symbol`，保留 peek 语义） |
| 2 | 忽略 | `_` | `_`, `2*_`, `3*_` | 忽略该字段 |
| 3 | 符号 | `symbol(xxx)` | `symbol(HTTP)` | 精确匹配 |
| 4 | 布尔 | `bool` | `true`, `false` | 布尔值 |
| 5 | 字符串 | `chars` | `"hello"` | 任意字符串 |
| 6 | 整数 | `digit` | `123`, `8080` | 整数 |
| 7 | 浮点 | `float` | `3.14`, `0.01` | 浮点数 |
| 8 | 序列号 | `sn` | `ABC123XYZ` | 自动生成序列号 |

### 时间类型

| # | 类型 | 标识符 | 样例 | 说明 |
|---|------|--------|------|------|
| 9 | 通用时间 | `time` | `2023-05-15 07:09:12` | 自动识别多种格式 |
| 10 | ISO 8601 | `time_iso` | `2023-05-15T07:09:12Z` | ISO 8601 标准 |
| 11 | RFC 3339 | `time_3339` | `2022-03-21T12:34:56+00:00` | RFC3339 标准 |
| 12 | RFC 2822 | `time_2822` | `Mon, 07 Jul 2025 09:20:32 +0000` | 邮件时间格式 |
| 13 | CLF 时间 | `time/clf` | `06/Aug/2019:12:12:19 +0800` | Apache/Nginx 日志 |
| 14 | Unix时间戳 | `time_timestamp` | `1647849600` | Unix 秒级时间戳 |

> ⚠️ 时间子类型的命名：`time_iso` / `time_3339` / `time_2822` / `time_timestamp` 用**下划线**，唯独 CLF 用**斜杠** `time/clf`（`time_clf` 无效）。

### 网络类型

| # | 类型 | 标识符 | 样例 | 说明 |
|---|------|--------|------|------|
| 15 | IP地址 | `ip` | `192.168.1.100`, `::1` | IPv4/IPv6 地址 |
| 16 | IP网段 | `ip_net` | `192.168.0.0/24` | CIDR 网段 |
| 17 | 域名 | `domain` | `example.com` | 域名 |
| 18 | 邮箱 | `email` | `user@example.com` | 邮箱地址 |
| 19 | 端口 | `port` | `8080`, `443` | 端口号 |
| 20 | URL | `url` | `http://example.com/path` | 完整 URL |

### 编码类型

| # | 类型 | 标识符 | 样例 | 说明 |
|---|------|--------|------|------|
| 21 | 十六进制 | `hex` | `48656c6c6f` | 十六进制数据 |
| 22 | Base64 | `base64` | `aGVsbG8=` | Base64 编码 |

### 结构化类型

| # | 类型 | 标识符 | 样例 | 说明 |
|---|------|--------|------|------|
| 23 | 键值对 | `kvarr` | `key=value` | KV 格式，默认自动类型推断 |
| 24 | 快速键值对 | `kvarr_raw` | `key=value` | KV 格式，默认 value 按 `chars` 输出 |
| 25 | 单键值对 | `kv` | `key=value` | 单个 key=value 对 |
| 26 | JSON | `json` | `{"k":"v"}` | JSON 对象 |
| 27 | 严格JSON | `exact_json` | `{"k":"v"}` | 严格验证 JSON |
| 28 | 坏JSON | `bad_json` | `{"k":"v"` | 按原始文本接受（输出类型 `chars`） |
| 29 | 数组 | `array` | `[1,2,3]` | 数组 |
| 30 | 数字数组 | `array/digit` | `[1,2,3]` | 数字数组 |
| 31 | 字符串数组 | `array/chars` | `["a","b"]` | 字符串数组 |
| 32 | XML | `xml` | `<root><k>v</k></root>` | XML 文档，按元素名/路径提取 |
| 33 | 对象 | `obj` | `{"k":"v"}` | JSON 对象；`json(obj@path)` 时把该路径整体收成一个 obj 字段 |

### 协议类型

| # | 类型 | 标识符 | 样例 | 说明 |
|---|------|--------|------|------|
| 34 | HTTP请求 | `http/request` | `GET /path HTTP/1.1` | HTTP 请求行 |
| 35 | HTTP状态 | `http/status` | `200`, `404` | HTTP 状态码 |
| 36 | User-Agent | `http/agent` | `Mozilla/5.0...` | 浏览器 UA |
| 37 | HTTP方法 | `http/method` | `GET`, `POST` | HTTP 方法 |

### 特殊类型

| # | 类型 | 标识符 | 样例 | 说明 |
|---|------|--------|------|------|
| 38 | 身份证 | `id_card` | `110101199001011234` | 18 位身份证 |
| 39 | 手机号 | `mobile_phone` | `13800138000` | 11 位手机号 |
| 40 | 协议文本 | `proto_text` | 协议格式 | 协议文本解析 |
| 41 | 自动识别 | `auto` | 自动推断 | 自动类型推断 |

---

## 🔧 语法元素

### 基本结构

```wpl
package 包名 {
  rule 规则名 {
    |预处理管道|
    (字段列表)
  }
}
```

### 注释

WPL 支持 `//` 单行注释，解析前由 `CommentParser` 预处理剥离，可写在 `package`/`rule` 之间、规则体内等任意位置：

```wpl
// 顶层注释
package demo {
  rule hello {
    // 字段内注释
    (chars:name, digit:age)
  }
}
```

注意事项：
- 注释在解析前由 `CommentParser` 预处理剥离，不影响匹配行为
- WPL 的 `//` 是唯一注释形式：`#` 不能用作注释（与 `#[...]` 注解前缀冲突，详见[注解](#-注解)）
- 示例规则中常用 `//` 标注字段含义或输入样例

> 与 OML 的区别：OML 无注解语法，同时支持 `//` 和 `#` 两种注释（见 `tree-sitter-oml`）。

### 字段定义完整语法

```
[N*] DataType [ (symbol) ] [ (subfields) ] [:name] [ [len] ] [ format ] [ sep ] { | pipe }
```

| 部分 | 说明 | 示例 |
|------|------|------|
| `[N*]` | 重复计数 | `kvarr`, `3*ip` |
| `DataType` | 数据类型 | `digit`, `ip`, `json` |
| `(symbol)` | 符号内容 | `symbol(GET)` |
| `(subfields)` | 子字段列表 | `json(chars@name)` |
| `:name` | 字段命名 | `:status`, `:client_ip` |
| `[len]` | 长度限制 | `[100]` |
| `format` | 格式控制 | `<[,]>`, `"`, `^10` |
| `sep` | 分隔符 | `\,`, `\;`, `\0` |
| `\| pipe` | 管道函数 | `\|f_has(name)\|` |

### 格式控制

| 格式 | 语法 | 示例 | 说明 |
|------|------|------|------|
| 范围定界 | `<beg,end>` | `<[,]>`, `<{,}>` | 起止符号 |
| 引号 | `"` | `chars"` | 引号包裹 |
| 字符计数 | `N*` | `10*chars`, `5*_` | 按字符数 |

### 分组元信息

| 元信息 | 说明 | 示例 | 匹配行为 |
|--------|------|------|---------|
| `seq` | 顺序匹配（默认） | `seq(ip, digit, time)` | 按顺序依次匹配 |
| `alt` | 择一匹配 | `alt(ip, digit)` | 匹配其中一个 |
| `opt` | 可选匹配 | `opt(chars:tag)` | 分组失败不报错 |
| `some_of` | 尽可能多 | `some_of(ip, digit)` | 循环匹配 |

### 分隔符优先级

```
字段级(3) > 组级(2) > 上游(1)
```

| 分隔符 | 写法 | 说明 | 优先级 |
|--------|------|------|--------|
| 逗号 | `\,` | 逗号分隔 | 字段级 (3) |
| 分号 | `\;` | 分号分隔 | 字段级 (3) |
| 冒号 | `\:` | 冒号分隔 | 字段级 (3) |
| 空格 | `\s` | 空格分隔 | 字段级 (3) |
| 行尾 | `\0` | 读到行尾 | 字段级 (3) |
| 组分隔 | `(...)\sep` | 组级分隔 | 组级 (2) |
| 默认 | 无 | 继承上游 | 上游 (1) |

---

## 🎯 子字段语法

### JSON 子字段

```wpl
json(type@key, type@key, ...)
```

**示例：**
```wpl
# 基本提取
json(chars@name, digit@age)

# 嵌套路径
json(chars@user/name, digit@user/age)

# 可选字段
json(chars@name, opt(chars)@email)
```

### XML 子字段

```wpl
xml(type@path, type@path, ...)
```

`xml(...)` 把一个 XML 文档解析成字段，语义与 `json(...)` 对齐：

- **按路径取元素**：`chars@url` 取任意层级下名为 `url` 的元素（文档根元素透明），
  `chars@packet/sip` 取嵌套路径
- **与元素顺序无关**：元素在文档中的先后不影响输出，便于应对厂商版本差异
- **缺失元素静默跳过**：配置了但文档里没有，不报错、不产出字段；
  空元素（`<k></k>`、`<k/>`）对非 `chars` 类型同样按缺失处理，`chars` 保留空串
- **未声明的元素自动产出**：默认按 `chars` 输出（与 `json` 一致），用 `_@key` 可丢弃
- **文本实体已解码**：`&lt;` / `&amp;` / `&#xNN;` 会还原成原始字符；值的首尾空白会被裁剪
- **命名空间前缀被忽略**：`ns:url` 走 `url` 路径；文档前的 BOM 会被跳过
- **重复同名元素**：按出现顺序编号，首个保留原路径，其余命名为 `path/[i]`（与是否相邻无关）

**示例：**
```wpl
# 基本提取（类型按子字段声明转换）
xml(chars@url, ip@src_ip, digit@status_code)

# 嵌套路径 + 重命名
xml(chars@packet/sip:res_sip)

# 不写子字段：所有叶子元素按 chars 输出
(xml)
```

**限制：** 目前不解析元素属性，也不处理元素与子元素混排的文本；
`opt(...)` 对 `xml` 没有额外作用（缺失字段本来就跳过）；
只消费第一个根元素，其后内容留给后续字段。

**典型场景：外层 JSON 内嵌 XML**

厂商常把 XML 放在 JSON 的某个字段里（如深信服探针的 `result`）。
`json` 子字段的值是 **JSON 转义后的文本**，需要先 `json_unescape()` 还原，
再用分组管道交给 `xml(...)`：

```wpl
rule sangfor_probe_ips {
  (
    json(
      chars@logtype,
      ip@src_ip,
      chars@result | json_unescape() | (
        xml(
          chars@url:res_url,
          chars@user_agent:res_user_agent,
          digit@status_code:res_status_code,
        )
      )
    ) | f_chars_has(logtype, ips)
  )
}
```

### `bad_json`

```wpl
bad_json:name
```

**说明：**
- `bad_json` 输出的是原始文本，字段类型为 `chars`
- 适合接住“看起来像 JSON，但严格解析失败”的输入
- 推荐与 `json_like` 预处理一起使用，避免把普通文本误判为坏 JSON

**示例：**
```wpl
(bad_json:raw)
```

---

## 🧩 JSON-like 路由

### `json_like` 预处理

```wpl
|json_like|
```

**语义：**
- 这是规则前置的行 pipe
- 只做轻量 sniff，判断当前输入是否“像 JSON”
- 它不会提取字段，也不会做完整 JSON 解析

`json_like` 适合放在兜底规则前面，为 `bad_json` 提供保护。

### `json` 的内置 sniff

`json` 现在已经内置了 `json_like` 式的快速判断，所以：

```wpl
rule good_json {
  (json(chars@host, chars@method))
}
```

不需要再额外写：

```wpl
rule good_json {
  |json_like|
  (json(chars@host, chars@method))
}
```

### 推荐写法

当你希望把“合法 JSON”和“坏 JSON”分开处理时，推荐这样写：

```wpl
rule good_json {
  (json(chars@host, chars@method))
}

rule broken_json {
  |json_like|
  (bad_json:raw)
}
```

这套写法的行为是：
- 合法 JSON：由 `json(...)` 规则命中
- 损坏但像 JSON：由 `json_like + bad_json` 规则兜底
- 普通文本：不会被 `bad_json` 吃掉

### 性能含义

- `json_like` 是轻量判断，适合做前置过滤
- `json` 已经内置快速 sniff，因此对普通文本的拒绝成本明显更低
- 对“像 JSON 但损坏”的输入，先做 `json_like` 再走 `bad_json` 才有意义

### KV 子字段

```wpl
kvarr(type@key, type@key, ...)
```

**示例：**
```wpl
kvarr(chars@hostname, digit@port, opt(chars)@user)
```

### KvArr Raw 子字段

```wpl
kvarr_raw(type@key, type@key, ...)
```

`kvarr_raw` 使用第一个 `=` 或 `:` 作为 key/value 分隔符，默认不做类型推断，所有未声明的 value 都按 `chars` 输出；显式声明的 key 才按声明类型解析。

**示例：**
```wpl
kvarr_raw\,                    # b=123 -> b: chars("123")
                               # url:http://host:80/path -> url: chars("http://host:80/path")
kvarr_raw(digit@b)\,           # b=123 -> b: digit(123)
```

### 数组

```wpl
array[/subtype]
```

**示例：**
```wpl
array/digit:nums          # [1,2,3]
array/chars:items         # ["a","b"]
array/array/digit         # 嵌套数组
```

---

## 📝 注解

### tag 注解

```wpl
#[tag(key1:"value1", key2:"value2")]
package demo {
  rule x { (digit, time) }
}
```

### copy_raw 注解

```wpl
#[copy_raw(name:"raw_log")]
rule nginx_log {
  (ip, time, chars)
}
```

### copy_event_parse 注解

把原始 payload 复制给指定 rule 的 parser 解析，产出一条**独立的旁路 record**（不并入当前 record），由引擎按目标 rule 的 `wpl_key` 独立路由到对应 sink。

```wpl
#[copy_event_parse(rule:"/fun/raw_event")]
rule main { (json(chars@data)) }
```

- `rule` 的值是目标 rule 的引用：跨包用全路径 `pkg/rule`（如 `/fun/raw_event`），同包可用裸名（如 `raw_event`，引擎会按当前包名补全为全路径）。
- 目标 rule 只解析、不执行其自身注解。
- 目标 rule 通常标 `#[no_match]`（见下），避免它参与 `parse_event` 自动匹配抢在引用方之前产出残缺 record；但其 parser 仍由引擎保留供本注解注入。
- 旁路 record 与主 record 一样盖事件 meta（`wp_event_id` / `wp_src_key` / `wp_event_md5` 等），可用于跨 sink 关联。
- 引用不存在的 rule 是逻辑错误，引擎拒绝启动。

### no_match 注解

显式声明该 rule 不参与 `parse_event` 自动匹配。这类 rule 仅作 `copy_event_parse` 等显式调用的目标，不直接匹配事件。

```wpl
#[no_match]
rule raw_event { (chars\0) }
```

- 装配时仍为它建 pipeline（含 sink 绑定），供旁路 record 经其 `wpl_key` 路由；只是 `parse_event` 跳过它不自动匹配。
- 无参数 flag 注解。

### late 注解

声明该 rule **仍参与 `parse_event` 自动匹配，但固定排在普通 rule 之后**。

```wpl
package /app {
  rule json_err { (json(chars@level), json(chars@msg)) }
  rule kv_err   { (kvarr(chars@k, chars@v)) }

  #[late]
  rule catch_all { (chars\0) }
}
```

- 引擎按「先普通、后 late」分层尝试；`late` 规则即使命中次数很高，也不会被命中率排序提升到普通规则之前。
- `late` 层内部仍按命中次数降序排序，同分按声明顺序。
- 用于兜底规则（catch-all）：避免它因匹配面广、命中次数高而抢占更具体的规则。
- 无参数 flag 注解；可写在 rule 上，也可写在 package 上（整包所有规则继承）。
- 与 `#[no_match]` 同时声明时，`no_match` 优先（规则完全不自动匹配）。
- 注意：普通规则若已消费 ≥80% 的 payload，会直接返回 `Partial`，此时 `late` 规则不会再尝试；`late` 保证的是「最后尝试」，不是「普通规则必须完全失败」。

### 原始字符串（避免转义）

```wpl
#[tag(path:r#"C:\Program Files\App"#)]
package demo {
  rule x { (digit) }
}
```

---

## 💡 语法速查

### 常用模式

```wpl
# 字段命名
type:name              # digit:status

# 忽略字段
_                      # 忽略 1 个
N*_                    # 忽略 N 个

# 重复模式
kvarr                  # 自动解析KV
N*ip                   # 固定 N 次

# 可选分组
opt(chars:tag)         # 单个可选分组
opt(kvarr)             # 可选 KV 分组

# 格式控制
<[,]>                  # 方括号包裹
"                      # 引号包裹
^10                    # 固定 10 字符

# 分隔符
\,                     # 逗号
\;                     # 分号
\0                     # 行尾

# 子字段
json(chars@key)        # JSON 字段
kvarr(digit@port)      # KV 字段
xml(chars@url)         # XML 元素（顺序无关，缺失静默跳过）
@path/to/field         # 嵌套路径
```

---

## 相关文档

- 快速入门：[01-quickstart.md](./01-quickstart.md)
- 核心概念：[02-core-concepts.md](./02-core-concepts.md)
- 实战指南：[03-practical-guide.md](./03-practical-guide.md)
- 函数参考：[05-functions-reference.md](./05-functions-reference.md)
- 语法规范：[06-grammar-reference.md](./06-grammar-reference.md)
