// 这个属性用于隐藏未使用代码的警告。
#![allow(dead_code)]

#[derive(Debug)]
struct Person {
    name: String,
    age: u8,
}

// 单元结构体
struct Unit;

// 元组结构体
struct Pair(i32, f32);

// 带有两个字段的结构体
#[derive(Debug)]
struct Point {
    x: f32,
    y: f32,
}

// 结构体可以作为另一个结构体的字段
#[derive(Debug)]
struct Rectangle {
    // 可以通过指定左上角和右下角的位置
    // 来定义一个矩形。
    top_left: Point,
    bottom_right: Point,
}

impl Rectangle {
    pub fn rect_area(&self) -> f32 {
        let Rectangle { top_left: Point { x: l, y: t}, bottom_right: Point { x: r, y: b} } = self;
        (r - l) * (b - t)
    }
}

fn square(top_left: Point, r: f32) -> Rectangle {
    let Point{ x: left, y: top} = top_left;
    Rectangle { top_left, bottom_right: Point { x: left + r, y: top + r } }
}

fn main() {
    // 使用字段初始化简写语法创建结构体
    let name1 = String::from("Peter");
    let age = 27;
    let peter = Person { name: name1, age };

    // 打印结构体的调试信息
    println!("{:?}", peter);

    // 实例化一个 `Point`
    let point: Point = Point { x: 5.0, y: 2.0 };
    let another_point: Point = Point { x: 10.0, y: 5.0 };

    // 访问点的字段
    println!("点的坐标：({}, {})", point.x, point.y);

    // 使用结构体更新语法创建新的点，
    // 复用之前创建的点的字段
    let bottom_right = Point { ..another_point };

    // `bottom_right.y` 与 `another_point.y` 相同，
    // 因为我们使用了 `another_point` 的该字段
    println!("第二个点：({}, {})", bottom_right.x, bottom_right.y);

    // 使用 `let` 绑定解构点
    let Point { x: left_edge, y: top_edge } = point;

    let _rectangle = Rectangle {
        // 结构体实例化也是一个表达式
        top_left: Point { x: left_edge, y: top_edge },
        bottom_right: bottom_right,
    };

    println!("矩形 {:?} 的面积 {}", _rectangle, _rectangle.rect_area());

    // 实例化一个单元结构体
    let _unit = Unit;

    // 实例化一个元组结构体
    let pair = Pair(1, 0.1);

    // 访问元组结构体的字段
    println!("pair 包含 {:?} 和 {:?}", pair.0, pair.1);

    // 解构一个元组结构体
    let Pair(integer, decimal) = pair;

    println!("pair 包含 {:?} 和 {:?}", integer, decimal);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rect_area_works() {
        let r = Rectangle {
            top_left: Point { x: 10f32, y: 10.0 },
            bottom_right: Point { x: 20f32, y: 20.0 }
        };
        assert_eq!(r.rect_area(), 100f32);
    }

    #[test]
    fn square_works() {
        let top_left = Point { x: 100f32, y: 200f32 };
        let s = square(top_left, 20f32);
        let Rectangle {
            top_left: Point { x: left, y: top },
            bottom_right: Point { x: right, y: bottom }
        } = s;
        assert_eq!(left, 100f32);
        assert_eq!(top, 200f32);
        assert_eq!(right, 120f32);
        assert_eq!(bottom, 220f32);
        assert_eq!(s.rect_area(), 400f32);
    }
}
