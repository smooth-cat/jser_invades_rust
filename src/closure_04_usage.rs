use std::thread;


//   ←   ←  ←   ←   ←             
//   ↓      ↓       ↑
//  Fn : FnMut : FnOnce ，一般使用 FnMut 如果确定 f 在高阶函数中只调用一次可以使用 FnOnce
pub fn demo() {
  let arr = vec![1, 2, 3];
  /*----------------- 大部分是 FnMut -----------------*/
  // FnOnce 只能执行一次 ，Fn 不能修改值
  arr.iter().for_each(|item| {
    println!("{item}");
  });
  
  /*----------------- 回调型闭包 -----------------*/
  fn run(mut f: impl FnMut()) {
    f();
  }
  run(|| {
    println!("函数");
  });

  /*----------------- 高阶函数 -----------------*/
  // fn hof<T: FnMut()>() -> T {
  fn hof() -> impl FnMut() {
    let mut a = String::from("f");
    // 闭包要在声明的作用域外调用
    return move || {
      a.push('o');
      println!("{a}");
    };
  }

  let mut add_o = hof();
  add_o();
  add_o();
  add_o();

  /*----------------- 多线程 -----------------*/
  let v = 10;
  thread::spawn(move || {
    println!("{v}");
  });

  /*----------------- 闭包生命周期 -----------------*/
  fn big(f: impl for<'a> Fn(&'a i32, &'a i32) -> &'a i32) {
    let v1 = 1;
    let v2 = 2;
    let _foo = f(&v1, &v2);
    {
      let v3 = 3;
      let _bar = f(&v2, &v3);
    }
  }
  big(|a, b| if *a > *b { a } else { b });
}

#[test]
fn run() { demo() }