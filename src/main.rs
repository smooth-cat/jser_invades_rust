mod closure_01_mock;
mod closure_03_catch;
mod closure_life_time;
mod closure_iterator;
mod closure_pitfalls;

fn main() {
  let demos: &[(&str, fn())] = &[
    ("1. 闭包定义与语法", closure_01_mock::demo),
    ("2. 三大 Trait 模型与捕获方式", closure_03_catch::catch),
    ("4. 闭包作为参数", closure_life_time::demo),
    ("5. 闭包 + 迭代器", closure_iterator::demo),
    ("6. 常见坑", closure_pitfalls::demo),
  ];

  for (title, demo) in demos {
    println!("\n{:=^60}", format!(" {title} "));
    demo();
  }
}
