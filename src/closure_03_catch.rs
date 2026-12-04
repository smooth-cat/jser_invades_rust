// 1. 闭包定义与语法
// JS:  const add = (a, b) => a + b;
// Rust: let add = |a, b| a + b;

use std::{mem, ptr};
#[allow(unused)]
pub fn catch() {
  /*----------------- 所有权转移， 捕获值 -----------------*/
  let a = String::from("a");
  let once = || {
    let _temp = a;
    // mem::drop(_temp);
  };
  // println!("{a}"); // 所有权归闭包，无法使用
  once();

  /*----------------- 其他情况 捕获指针 -----------------*/
  let mut b = String::from("b");
  let read = || {
    let _temp = &b;
  };
  // let write = &mut b; // 捕获读指针，读写互斥
  read();

  let mut c = 10;
  let read_num = || {
    let _temp = &c;
  };
  // c = 20; // 捕获读指针，读写互斥
  read_num();

  let mut d = 10; // 4字节
  let copy = || {
    let _temp = d;
  };
  // d = 20; // 捕获读指针，读写互斥
  copy();
  // let raw_ptr = &copy as *const _ as *const &i32;
  // let copy2: &i32 = unsafe { std::ptr::read(raw_ptr) };
  // println!("copy: {:p}, d_ptr: {:p}", copy2, &d);
}

#[allow(unused)]
/*----------------- move: 所有捕获 都是栈内存拷贝 -----------------*/
pub fn catch_move() {
  let a = String::from("b");
  let once = move || {
    let _temp = a;
  };
  // println!("{a}");
  once();

  /*----------------- 即使代码用指针，也按值捕获 -----------------*/
  let b = String::from("b");
  let read = move || {
    let _temp = &b;
  };
  read();

  let mut c = 10; 
  let read_num = move || {
    let c_ptr = &c;  
    println!("   c_ptr 指向地址: {:p}, c_ptr: {}", c_ptr, c_ptr);
  };
  c = 20;
  read_num();
  println!("read_num 闭包地址: {:p}", &read_num);
  
  
  let d = 10;
  let copy = move || {
    let _temp = d;
  };
  copy();
}

#[test]
fn run() {
  // catch();
  catch_move();
}
