pub fn demo_type_transform() {
  /*----------------- Rust &str 转 String -----------------*/
  // 使用静态方法 from
  let string = String::from("切片");

  // 通过 into(self: T) -> U 抽象实现， Into 779 行
  let string: String = "切片".into();



  /*----------------- 自己实现一个类型转换 -----------------*/
  struct Person {
    name: String,
  }

  // 实现
  impl From<&'static str> for Person {
    fn from(e: &'static str) -> Person {
      Person {
        name: e.to_string(),
      }
    }
  }

  // 使用静态方法 from
  let ming = Person::from("小明");

  // 使用实例方法 Into
  let ming: Person = "小明".into();


  
  /*----------------- 同理也可以 实现 f64 转 People -----------------*/
  impl From<f64> for Person {
    fn from(num: f64) -> Person {
      Person {
        name: format!("数字人：{num}"),
      }
    }
  }
}
