// macro_rules! all_types {
//     ($e:expr) => {};      // 表达式
//     ($i:ident) => {};     // 标识符
//     ($t:ty) => {};        // 类型
//     ($p:pat) => {};       // 模式
//     ($s:stmt) => {};      // 语句
//     ($b:block) => {};     // 代码块
//     ($item:item) => {};   // 项目（函数、结构体等）
//     ($l:literal) => {};   // 字面量
//     ($path:path) => {};   // 路径
//     ($tt:tt) => {};       // 单个语法树标记
//     ($v:vis) => {};       // 可见性修饰符
//     ($life:lifetime) => {}; // 生命周期
//     ($m:meta) => {};      // 元数据
// }


macro_rules! my_macro {
    () => {
        println!("Check out my macro!");
    };
}

fn main() {
    // TODO: Fix the macro call.
    my_macro!();
}
