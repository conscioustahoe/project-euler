fn main() {
	let mut n: u64 = 600_851_475_143;
	let limit = (n as f64).sqrt() as usize + 1;

	let mut is_prime = vec![true; limit + 1];
	is_prime[0] = false;
	is_prime[1] = false;

	let mut i = 2;

	while i * i <= limit {
		if is_prime[i] {
			let mut j = i * i;
			while j <= limit { is_prime[j] = false; j += i;}
		}
		i += 1;
	}

	let mut largest: u64 = 1;
	for p in 2..=limit {
		if !is_prime[p] {continue;}
		let p = p as u64;
		while n % p == 0 {n /= p; largest = p;}
		if n == 1 {break;}
	}

	if n > 1 {largest = n;}

	println!("Answer: {largest}");
}
