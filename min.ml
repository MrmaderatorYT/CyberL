fn add(a int, b int) int =
    return a + b;
end

fn main() int =
    let x int = add(1, 1);
    let y int = add(x, 3);
    print(y);
    print(x);
    return 0;
end