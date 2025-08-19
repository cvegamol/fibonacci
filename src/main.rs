fn main() {
    println!("Hello, world!");
    let n = 22;
    println!("El {}-ésimo número de Fibonacci es {}", n, fibonnacci(n));

}

fn fibonnacci(n: i32)->i32{
    if n == 0 {
        0
    }else if n == 1 {
        1
    }  else {
        fibonnacci(n - 1) + fibonnacci(n-2)

    }
}