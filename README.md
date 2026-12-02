# JSer 入侵 Rust
# 第 9 集 错误处理

目标：学习 `Result<T, E>`、自定义错误类型、`?` 运算符、`From` 自动转换和 `panic`，理解 Rust "错误也是一个值"的设计。

## 学习路线

### 1. JS 的 throw 是"隐藏通道"，Rust 把错误放进返回值

JS 里一个函数会不会 throw，签名完全看不出来，只能靠文档和自觉；忘了 `try/catch` 就运行时炸：

```js
// JS：签名看不出会 throw，调用方要么 try/catch 要么裸奔
function parseAge(s: string): number {
  const n = parseInt(s, 10);
  if (Number.isNaN(n)) throw new Error(`'${s}' 不是合法年龄`);
  return n;
}
```

Rust 的选择：**错误也是一个普通的值**，用 enum 装：

```rust
enum Result<T, E> {
    Ok(T),  // 成功
    Err(E), // 失败
}
```

于是函数签名会"自首"：`fn parse_age(s: &str) -> Result<u8, String>` —— 成功返回 `u8`，失败返回 `String`。返回值不处理，编译器直接警告（`Result` 标了 `#[must_use]`）。Rust 里没有"漏写 try/catch"这回事，不处理 `Err` 过不了编译警告这一关。

### 2. 手写 MyResult：Result 真的只是个普通 enum

`unwrap` / `unwrap_or` / `map` 这些方法，全靠 `match` 手写出来（见 `src/err_01_result.rs`）：

```rust
impl<T, E> MyResult<T, E> {
    // 官方 Result::unwrap 也要求 E: Debug，panic 时才能把错误打出来
    fn unwrap(self) -> T where E: std::fmt::Debug {
        match self {
            MyResult::Ok(v) => v,
            MyResult::Err(e) => panic!("called `unwrap` on an `Err` value: {e:?}"),
        }
    }

    fn unwrap_or(self, fallback: T) -> T {
        match self {
            MyResult::Ok(v) => v,
            MyResult::Err(_) => fallback,
        }
    }
}
```

对照 JS：相当于把 `try { ... } catch { ... }` 变成了一个普通的返回值，可以用 `map` 链式加工，也可以拿去当参数传。

### 3. 自定义错误类型：每种失败一个变体

用 enum 穷举业务里所有可能的失败，变体还能携带现场数据（见 `src/err_02_custom.rs`）：

```rust
enum SignupError {
    EmptyName,       // 名字为空
    AgeTooSmall(u8), // 携带实际年龄
    BadEmail(char),  // 携带非法字符
}
```

再给它实现两个 trait，错误才算"成年"：

```rust
// 实现 Display：错误能用 {} 打印成人话
impl fmt::Display for SignupError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            SignupError::EmptyName => write!(f, "名字不能为空"),
            SignupError::AgeTooSmall(n) => write!(f, "年龄 {n} 太小，至少 18 岁"),
            SignupError::BadEmail(c) => write!(f, "邮箱里有非法字符 '{c}'"),
        }
    }
}

// 实现 Error trait：成为"标准错误"，能被 Box<dyn Error> 收编（下一节）
impl std::error::Error for SignupError {}
```

调用方用 `match` 穷尽处理每种错误：

```rust
match signup(name, age, email) {
    Ok(msg) => println!("成功: {msg}"),
    Err(e) => println!("失败: {e}"), // {e} 走 Display
}
```

少写一个分支试试？`error[E0004]: non-exhaustive patterns` 直接编译失败——这正是上一集 `match` 穷尽性检查的用武之地。对照 JS 的 `class AgeTooSmallError extends Error` + `instanceof` 链，Rust 用类型系统把"错误分类"这件事做成了编译期保证。

### 4. ? 运算符：失败自动提前 return

一层函数要处理多种失败时，手动 `match` 会样板代码爆炸：

```rust
let text = match fs::read_to_string(path) {
    Ok(t) => t,
    Err(e) => return Err(format!("读文件失败: {e}")),
};
let age = match text.trim().parse::<u8>() {
    Ok(n) => n,
    Err(e) => return Err(format!("解析失败: {e}")),
};
```

用 `?` 一行顶一个 match：

```rust
fn load_age(path: &str) -> Result<u8, Box<dyn Error>> {
    let text = fs::read_to_string(path)?; // 失败就直接 return Err
    let age = text.trim().parse::<u8>()?;
    Ok(age)
}
```

`x?` 约等于：

```rust
match x {
    Ok(v) => v,
    Err(e) => return Err(From::from(e)), // 注意：还会先做 From 转换！
}
```

对照 JS 的 `async` 函数：`throw` 自动向上冒泡，`await` 会处理 rejection——`?` 就是编译期版本的"自动冒泡"，但错误类型必须对得上（靠 `From`，见下一节）。

### 5. From trait：让 ? 自动"升级"错误类型

`?` 要求两边的错误类型能通过 `From` 转换。自己定义的 `ConfigError` 只要实现 `From<底层错误>`，`?` 就会自动完成包装：

```rust
enum ConfigError {
    Io(std::io::Error),
    Parse(ParseIntError),
    OutOfRange(u8),
}

impl From<std::io::Error> for ConfigError {
    fn from(e: std::io::Error) -> Self {
        ConfigError::Io(e)
    }
}

fn load_age_custom(path: &str) -> Result<u8, ConfigError> {
    let text = fs::read_to_string(path)?; // 自动: io::Error -> ConfigError::Io
    let age = text.trim().parse::<u8>()?; // 自动: ParseIntError -> ConfigError::Parse
    Ok(age)
}
```

标准库还自带一个"万能错误桶" `Box<dyn Error>`：任何实现了 `Error` trait 的类型都能自动 `From` 进去，原型阶段返回 `Result<T, Box<dyn Error>>` 最省事。

### 6. main 也能返回 Result

`main` 返回 `Result` 时，`Err` 会被运行时打印成 `Error: ...` 并以退出码 1 结束进程——对应 JS 顶层的 `uncaughtException` / `process.exitCode = 1`：

```rust
fn main() -> Result<(), Box<dyn Error>> {
    let age = load_age("config.txt")?; // 失败？进程到此为止
    Ok(())
}
```

教程里 `main.rs` 用 `if let Err(e) = demo()` 接住，相当于在最外层放了一个顶层 try/catch。

### 7. panic!/unwrap/expect：不可恢复错误

`panic!` 是"程序有 bug"的信号，不是正常业务流程——类比 JS 里 throw 出去没人 catch：

```rust
let n = "42".parse::<i32>().unwrap(); // 确定 Ok 时直接拿值
let bad = "abc".parse::<i32>();
// bad.unwrap();                // panic: called `Result::unwrap()` on an `Err` value: ...
// bad.expect("解析年龄失败");   // panic: 解析年龄失败: ... —— expect 可加现场说明
```

预期中的失败，用组合子兜底而不是崩进程：

```rust
"abc".parse::<i32>().unwrap_or(-1);          // 给默认值
"abc".parse::<i32>().unwrap_or_else(|e| 0);  // 闭包里还能拿到错误打日志
"abc".parse::<i32>().ok();                   // Result -> Option，丢弃错误详情
"abc".parse::<i32>().map_err(|e| format!("业务层错误: {e}")); // 只加工 Err 那一侧
```

`std::panic::catch_unwind` 可以像 JS try/catch 一样接住 panic，但极少用——Rust 的哲学是让错误以 `Result` 的形式在类型里流动，而不是靠接异常。

### 8. 处理策略速查

| 场景 | JS 习惯 | Rust 推荐 |
| --- | --- | --- |
| 用户输错 / 文件不存在 / 网络断了 | `throw new Error(...)` | 返回 `Result`，交给调用方 |
| 程序 bug / 不变量被破坏 | 也是 `throw` | `panic!` / `unwrap`，快速崩溃 |
| 想偷懒不处理 | 裸奔（反正编译器不管） | 原型用 `Box<dyn Error>`，生产再细化 |
| 错误分类 | `instanceof` 自定义 Error 类 | enum 变体 + `match` 穷尽 |

要点：

- `Result<T, E>` 是普通 enum，错误是值，签名自首，`#[must_use]` 逼你处理；
- 自定义错误 = enum 变体 + `Display`（打印）+ `Error`（标准错误）；
- `?` = "解出 Ok 继续跑，Err 自动 `From` 转换后提前 return"；
- `Box<dyn Error>` 是万能错误桶，原型专用，讲究的项目用自定义错误 enum；
- 预期失败用 `Result`，程序 bug 用 `panic`，示例代码才 `unwrap` 图省事。