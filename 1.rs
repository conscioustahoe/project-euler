fn main() {
	let mut answer: u64 = 0;

	for i in 1..1000 {
		if i % 3 == 0 || i % 5 == 0 { answer += i ;}
	}
	
	println!("Answer: {answer}");
}
