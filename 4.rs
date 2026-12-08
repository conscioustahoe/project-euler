use std::cmp::max;

fn main() {

	let mut answer: usize = 0;

	for i in (100..=999).rev() {
		for j in (100..=i).rev() {
			if is_palindrome(i*j) { answer = max(answer, i*j); break; }
		}
	}

	println!("Answer: {answer}");
}

fn is_palindrome(x: usize) -> bool {
	let mut n = x;
	let mut reversed: usize = 0;

	while n > 0 {
		reversed = reversed * 10 + n % 10;
		n /= 10;
	}

	reversed == x
}
