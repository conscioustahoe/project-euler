fn main() {
	let a: u128 = 1;
	let n: u128 = (813_000 - 2) / 2;

	let count = n + 1;
	let sum_k = n * (n + 1) / 2;
	let sum_k2 = n * (n + 1) * (2 * n + 1) / 6;

	let answer = (a * a * count) + (4 * a * sum_k) + (4 * a * a * sum_k2);

	println!("Answer: {answer}");
}
