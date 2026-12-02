use anyhow::Context;
use std::{io, num::ParseIntError};
/*----------------- 使用 thiserror 罗列 错误 -----------------*/
pub fn test_thiserror() {
  // 帮助用户实现了 From、Display、Error 这三个 trait
  #[derive(thiserror::Error, Debug)]
  enum MyErr {
    // 自定义 404 报错
    #[error("找不到页面")]
    NotFound,
    // 自定义 403 禁止访问
    #[error("禁止访问")]
    Forbidden,
    #[error("转 int 报错: {0}")] // 相当于 Impl Display， {0} 表示元组第一个值
    ParseIntErr(#[from] ParseIntError), // #[from] 相当于 impl From<ParseIntError> ...
  }
}

pub fn test_anyhow() {
  // 最常用姿势：函数返回 anyhow::Result<T>，任何错误都能用 ? 直接向上抛
  fn parse_int(s: &str) -> anyhow::Result<i32> {
    let n: i32 = s.parse()?; // ParseIntError 自动转成 anyhow::Error
    if n < 0 {
      anyhow::bail!("数字不能为负数: {n}"); // bail!：构造错误并提前 return Err
    }
    Ok(n)
  }

  // 上层统一 match 收口：{:?} 打印带上下文的错误链
  for s in ["42", "abc", "-1"] {
    match parse_int(s) {
      Ok(n) => println!("parse_int({s}) = {n}"),
      Err(e) => println!("parse_int({s}) 失败: {e:?}"),
    }
  }

  fn read_config(path: &str) -> anyhow::Result<String> {
    // io::Error 自动转成 anyhow::Error，with_context 给错误添加上下文
    let content =
      std::fs::read_to_string(path).with_context(|| format!("读取配置文件失败: {path}"))?;
    Ok(content)
  }

  // 手动构造错误：anyhow!(...) / bail!(...)
  let _manual = anyhow::anyhow!("手动构造的错误: {}", "演示");

  if let Err(e) = read_config("不存在的文件.toml") {
    println!("{e:#}"); // {:#} 分行打印完整错误链
  }
}

/*
 如果您希望设计自定义的错误类型，以便在发生故障时调用者能够收到您指定的确切信息，请使用 `thiserror`。
 这通常适用于库类代码。如果您不关心函数返回的错误类型，
 只是希望代码简洁易用，请使用`Anyhow` 。这在应用程序类代码中很常见。
*/

pub fn test_thiserror_anyhow() {
  // ① thiserror 定义“业务/库层”错误：精确枚举，可被上层匹配
  #[derive(thiserror::Error, Debug)]
  enum AppError {
    #[error("缺少必要配置: {0}")]
    Missing(String),
    #[error(transparent)] // 原样转发 Display 与 source
    Io(#[from] std::io::Error), // #[from]：io::Error 自动转成 AppError::Io
    #[error(transparent)]
    Other(#[from] anyhow::Error), // 兜底：把 anyhow 错误并入本枚举
  }

  // ② 底层函数：返回 thiserror 的具体错误类型
  fn load_config(path: &str) -> Result<String, AppError> {
    if path.is_empty() {
      return Err(AppError::Missing("配置文件路径不能为空".into()));
    }
    let content = std::fs::read_to_string(path)?; // io::Error 经 #[from] 自动转换
    Ok(content)
  }

  // ③ 应用层函数：返回 anyhow::Result，thiserror 错误经 ? 自动转 anyhow::Error
  fn run(path: &str) -> anyhow::Result<String> {
    if path.contains("blocked") {
      anyhow::bail!("路径被禁止: {path}"); // anyhow 错误可经 #[from] 转 AppError::Other
    }
    let content = load_config(path).with_context(|| format!("启动失败: {path}"))?; // 添加上下文
    Ok(content)
  }

  // ④ 需要精确分支处理时，downcast 回 thiserror 枚举
  fn handle(path: &str) -> anyhow::Result<()> {
    match run(path) {
      Ok(content) => println!("读取成功: {path}，{} 字节", content.len()),
      Err(e) => match e.downcast_ref::<AppError>() {
        Some(AppError::Missing(field)) => println!("业务错误: {field}"),
        Some(AppError::Io(io)) => println!("IO 错误: {io}"),
        Some(AppError::Other(_)) => println!("anyhow 错误"),
        None => println!("其他错误: {e:#}"), // 打印完整错误链
      },
    }
    Ok(())
  }

  let _ = handle("Cargo.toml"); // 成功
  let _ = handle(""); // Missing 业务错误
  let _ = handle("no_such.toml"); // Io 错误 + 上下文
  let _ = handle("blocked.toml"); // bail! 出的纯 anyhow 错误（downcast 为 None）
}

