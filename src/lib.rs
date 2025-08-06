pub fn nth(n: u32) -> u32 {
    let mut count = 0;
    let mut prime_num = 2;
    while count <= n {
        if is_prime(prime_num) {
            count += 1;
        }
        prime_num += 1;
    }
    prime_num - 1
}

pub fn is_prime(num: u32) -> bool {
    if num < 2 {
        return false;
    }

    for i in 2..=((num as f64).sqrt() as u32) {
        if num % i == 0 {
            return false;
        }
    }
    true
}
