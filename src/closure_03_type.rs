use std::mem;
fn run_once<F: FnOnce(i32) -> i32>(f: F) {
  f(10);
}

fn run_mut(mut f: impl FnMut(i32) -> i32) {
  f(10);
}

fn run_fn(f: impl Fn(i32) -> i32) {
  f(10);
}

pub fn demo() {
  /*----------------- FnOnce 可以有所有权转移，可执行一次 -----------------*/
  let source = String::from("hello");
  let once = |v| {
    let _temp = source;
    return v;
  };
  run_once(once);

  /*----------------- FnMut 无所有权转移，可执行多次 -----------------*/
  let mut value = String::from("js");
  let mutable = |v| {
    let temp = &mut value;
    temp.push_str(" is good");
    return v;
  };
  run_mut(mutable);
  println!("value：{value}");

  /*----------------- Fn 无写指针 -----------------*/
  let n = 30;
  let readonly = |v| {
    let temp = n;
    return temp;
  };
  run_fn(readonly);
}

