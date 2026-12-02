use std::{error::Error, fmt::Display, num::ParseIntError};
/* rust 实现了 任意 Error 转 Box
boxed/convert.rs 493 行
impl<'a, E: Error + 'a> From<E> for Box<dyn Error + 'a> {
  fn from(err: E) -> Box<dyn Error + 'a> {
    Box::new(err)
  }
}
*/
/*----------------- 罗列项目中发生的 标准库 错误 -----------------*/
pub fn error_transform() {
  // 优点：有具体 error 类型， 缺点：每遇到一个问题都要手动转换
  #[derive(Debug)]
  enum MyErr {
    // 自定义 404 报错
    NotFound,
    // 自定义 403 禁止访问
    Forbidden,
    // rust 标准库 Error
    ParseIntErr(ParseIntError),
  }

  impl From<ParseIntError> for MyErr {
    fn from(e: ParseIntError) -> Self {
      MyErr::ParseIntErr(e)
    }
  }

  fn parse_int(input: &str) -> Result<i32, MyErr> {
    let value = input.parse::<i32>()?;
    Ok(value)
  }

  /*----------------- 为 MyErr 实现错误日志，还需要以下 Trait -----------------*/
  impl Error for MyErr {
    // 提取原始错误
    fn source(&self) -> Option<&(dyn Error + 'static)> {
      match self {
        MyErr::ParseIntErr(e) => Some(e),
        _ => None,
      }
    }
  }

  impl Display for MyErr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
      match self {
        MyErr::NotFound => write!(f, "找不到页面"),
        MyErr::Forbidden => write!(f, "禁止访问"),
        MyErr::ParseIntErr(e) => write!(f, "转 int 报错: {}", e),
      }
    }
  }
}

/*----------------- 通过泛型直接将所有 std 错误都转换成 BuiltIn -----------------*/
pub fn error_abstract_transform() {
  // 优点：所有 Error 被统一成 MyErr， 缺点：无法判断具体是什么错误
  enum MyErr {
    // 自定义 404 报错
    NotFound,
    // 自定义 403 禁止访问
    Forbidden,
    // rust 内置 Error
    BuiltIn(Box<dyn Error>),
  }

  impl<E> From<E> for MyErr
  where
    E: Into<Box<dyn Error>>, // 这个泛型的意思是，e.into() => Box<dyn Error>
  {
    // 静态方法
    fn from(e: E) -> Self {
      MyErr::BuiltIn(e.into())
    }
  }

  // rust 自动生成
  // impl Into<Box<dyn Error>> for ParseIntError // 成员方法
  fn parse_int(input: &str) -> Result<i32, MyErr> {
    // let box_err: Box<dyn Error> = input.parse::<i32>().unwrap_err().into();
    // let my_err = MyErr::from(box_err);
    // ParseIntError -> Box<dyn Error> -> MyError
    let value = input.parse::<i32>()?;
    Ok(value)
  }
}
