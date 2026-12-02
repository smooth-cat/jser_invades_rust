#[test]
fn run() { demo() }
pub fn demo() {
  use_struct();
  use_closure();
}
/*----------------- 使用结构体 -----------------*/
pub struct Expand {
  count: i32,
}
impl Expand {
  fn expand(&self, times: i32) -> i32 {
    self.count * times
  }
}
pub fn use_struct() {
  let count = 1;
  let obj = Expand { count };
  let two = obj.expand(2);
  let three = obj.expand(3);
  println!("结构体: {three}");
}
/*----------------- 使用闭包语法 -----------------*/
pub fn use_closure() {
  let count = 1;
  let expand = |times: i32| -> i32 {
    count * times
  };
  let two = expand(2);
  println!("闭包: {two}");
}