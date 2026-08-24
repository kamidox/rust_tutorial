#[allow(dead_code)]
fn tuple() {
    let triple = (3, -5, 2, 4);
    // TODO ^ 尝试为 `triple` 赋不同的值

    println!("告诉我关于 {:?} 的信息", triple);
    // match 可用于解构元组
    match triple {
        // 解构第二和第三个元素
        // 如果把 (0, y, z, ..) 换成 (0, y, z)，无法得到预期的结果
        // **match 第一个匹配的分支会被求值，并且必须覆盖所有可能的值**
        (0, y, z, ..) => println!("第一个是 `0`，`y` 是 {:?}，`z` 是 {:?}", y, z),
        (1, ..)  => println!("第一个是 `1`，其余的不重要"),
        (.., 2)  => println!("最后一个是 `2`，其余的不重要"),
        (3, .., 4)  => println!("第一个是 `3`，最后一个是 `4`，其余的不重要"),
        // `..` 可用于忽略元组中的其余部分
        _      => println!("它们是什么并不重要"),
        // `_` 表示不将值绑定到变量
    }
}

#[allow(dead_code)]
fn slice() {
    // 尝试改变数组中的值，或将其变成切片！
    let array = [-6, -2, 5, 6];

    match array {
        // 将第二个和第三个元素分别绑定到相应的变量
        [0, second, third, ..] =>
            println!("array[0] = 0，array[1] = {}，array[2] = {}", second, third),

        // 单个值可以用 _ 忽略
        [1, _, third, ..] => println!(
            "array[0] = 1，array[2] = {}，array[1] 被忽略了",
            third
        ),

        // 你也可以绑定一部分值并忽略其余的
        [-1, second, ..] => println!(
            "array[0] = -1，array[1] = {}，其他所有的都被忽略了",
            second
        ),
        // 下面的代码无法编译
        // [-1, second] => ...

        // 或者将它们存储在另一个数组/切片中（类型取决于
        // 正在匹配的值的类型）
        [3, second, tail @ ..] => println!(
            "array[0] = 3，array[1] = {}，其他元素是 {:?}",
            second, tail
        ),

        // 结合这些模式，我们可以，例如，绑定第一个和
        // 最后一个值，并将其余的存储在一个单独的数组中
        [first, middle @ .., last] => println!(
            "array[0] = {}，中间部分 = {:?}，array[2] = {}",
            first, middle, last
        ),
    }
}

#[allow(dead_code)]
fn structs() {
    struct Foo {
        x: (u32, u32),
        y: u32,
    }

    // 尝试更改结构体中的值，看看会发生什么
    let foo = Foo { x: (3, 2), y: 2 };

    match foo {
        Foo { x: (1, b), y } => println!("x 的第一个元素是 1，b = {}，y = {}", b, y),

        // 你可以解构结构体并重命名变量，
        // 顺序并不重要
        Foo { y: 2, x: i } => println!("y 为 2，i = {:?}", i),

        // 你也可以忽略某些变量：
        Foo { y, .. } => println!("y = {}，我们不关心 x 的值", y),
        // 这会导致错误：模式中未提及字段 `x`
        //Foo { y } => println!("y = {}", y),
    }

    let faa = Foo { x: (1, 2), y: 3 };

    // 解构结构体不一定需要 match 块：
    let Foo { x : x0, y: y0 } = faa;
    println!("外部：x0 = {x0:?}，y0 = {y0}");

    // 解构也适用于嵌套结构体：
    struct Bar {
        foo: Foo,
    }

    let bar = Bar { foo: faa };
    let Bar { foo: Foo { x: nested_x, y: nested_y } } = bar;
    println!("嵌套：nested_x = {nested_x:?}，nested_y = {nested_y:?}");
}

#[allow(dead_code)]
enum Temperature {
    Celsius(i32),
    Fahrenheit(i32),
}

#[allow(dead_code)]
fn guard() {
    let temperature = Temperature::Fahrenheit(50);
    // ^ TODO：尝试为 `temperature` 赋予不同的值

    match temperature {
        Temperature::Celsius(t) if t > 30 => println!("{}°C 高于 30°C", t),
        // `if condition` 部分 ^ 就是守卫
        Temperature::Celsius(t) => println!("{}°C 不高于 30°C", t),

        Temperature::Fahrenheit(t) if t > 86 => println!("{}°F 高于 86°F", t),
        Temperature::Fahrenheit(t) => println!("{}°F 不高于 86°F", t),
    }
}


fn main() {
    guard();
}
