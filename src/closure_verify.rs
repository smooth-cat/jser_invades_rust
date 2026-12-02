use std::mem;

pub fn verify() {
  let a = 10; // 4字节
  println!("a 的栈地址: {:p}", &a);
  let ptr_wrap = || {
    let _temp = &a;
  };
  let captured: &i32 = unsafe { std::ptr::read(&ptr_wrap as *const _ as *const &i32) };
  println!("ptr_wrap 捕获的地址: {:p}", captured);
  ptr_wrap();

  let copy = || {
    let _temp = a;
  };
  let captured: &i32 = unsafe { std::ptr::read(&copy as *const _ as *const &i32) };
  println!("copy 捕获的地址: {:p}", captured);
  copy();

  let b = String::from("b");
  let c: &str = &b;
  let stack = || {
    let _temp = &b;
  };
  stack();

  let heap = || {
    let _temp = c;
  };
  heap();

  let once = || {
    let _temp = b;
  };
  let captured: String = unsafe { std::ptr::read(&once as *const _ as *const String) };
  println!("捕获了String: {}", captured);
  mem::forget(captured);
  once();
}

#[test]
fn run() { verify() }