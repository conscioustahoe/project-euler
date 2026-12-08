fn upper_bound(n: usize) -> usize {
	if n < 6 { return 15; }

	let n = n as f64;
	(n * (n.ln() + n.ln().ln())).ceil() as usize
}

fn sieve(limit: usize) -> Vec<bool> {
	let mut is_prime = vec![true; limit+1];
	is_prime[0] = false;
	is_prime[1] = false;

	for i in 2..=limit {
		if i * i > limit { break; }
		if !is_prime[i] { continue; }
		
		for multiple in (i * i..=limit).step_by(i) {
			is_prime[multiple] = false;
		}
	}

	is_prime

}

fn nth_prime(n: usize) -> usize {
	let limit = upper_bound(n);
	let is_prime = sieve(limit);

	let mut count = 0;

	for k in 2..=limit {
		if is_prime[k] {
			count += 1;
			if count == n { return k;}
		}
	}

	panic!("upper bound was too small");
}

fn main() {

	println!("Answer: {}", nth_prime(10001));

}
