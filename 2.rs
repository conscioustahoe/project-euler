fn main() {
	let mut a: u64 = 1;
	let mut b: u64 = 2;
	let mut c: u64 = a + b;
	let limit: u64 = 4_000_000;
	let mut even_sum: u64 = 2;
	while c <= limit {
		
		if c % 2 == 0 {even_sum += c;}
		
		a = b; b = c; c = a + b;
	}

	println!("Answer: {even_sum}");
}
