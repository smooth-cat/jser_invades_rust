use crate::util::system_time;
pub fn demo() {
  handle_err_inside();
  pass_err();
}
fn random_res() -> Result<&'static str, &'static str> {
  let time = system_time();
  if time % 2 == 0 {
    Ok("偶数成功")
  } else {
    Err("奇数失败")
  }
}

/*----------------- 在函数内消化 error -----------------*/
fn handle_err_inside() {
  let result = random_res();
  /*----------------- 模式匹配 ⭕️不推荐 回调地狱 -----------------*/
  match &result {
    // 如果成功的处理又有 Result 类型就出现回调地狱
    Ok(value) => println!("成功: {value}"),
    Err(e) => println!("错误: {e}"),
  };

  /*----------------- 基于回调 ✅推荐 能给出默认值时使用-----------------*/
  let value = result.unwrap_or_else(|err| {
    println!("错误: {err}");
    "默认值"
  });

  /*----------------- if let ✅推荐 类似卫语句 适用于无返回值 场景 -----------------*/
  let result = random_res();
  if let Err(e) = result {
    println!("错误: {e}");
    return;
  }
  let value = result.unwrap();
}

/*----------------- ✅ 使用 ? 提前 返回错误 -----------------*/
fn pass_err() -> Result<&'static str, &'static str> {
  let result = random_res()?;
  let str = result.to_string();
  println!("结果: {str}");
  Ok("成功")
}
