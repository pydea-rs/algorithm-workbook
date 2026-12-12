pub fn divide(dividend: i32, divisor: i32) -> i32 {
    let mut dividend = dividend as i64;
    let mut divisor = divisor as i64;
    let mut sign = if divisor < 0 {
        divisor = -divisor;
        -1
    } else {
        1
    };
    if dividend < 0 {
        sign = -sign;
        dividend = -dividend
    }
    if dividend < divisor {
        return 0;
    }
    let mut t_div = divisor;
    let mut result: i64 = 1;
    let mut temp;
    while {
        temp = t_div << 1;
        temp
    } <= dividend
    {
        t_div = temp;
        result = result << 1;
    }
    dividend -= t_div;
    while dividend >= divisor {
        dividend -= divisor;
        result += 1;
    }
    if result >= 2147483648 {
        return if sign == 1 { 2147483647 } else { -2147483648 };
    }
    (if sign == -1 { -result } else { result }) as i32
}

fn main() {
    let a = 100;
    let b = -3;
    println!("{a} / {b} = {}", divide(a, b));
}
