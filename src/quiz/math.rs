use super::Quiz;
use std::time::{SystemTime, UNIX_EPOCH};

/// Quiz difficulty/type
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MathQuizType {
    SimpleAddSub,     // 1-99, single +/-
    AdvancedAddSub,   // 100-999, 2-3 terms with +/-
    AddSubMultiply,   // Mixed +/-/* operations
    Division,         // Clean divisions only
}

/// Mathematical operation type
#[derive(Clone, Copy, PartialEq)]
enum Operation {
    Add,
    Subtract,
    Multiply,
    #[allow(dead_code)]
    Divide, // Included for completeness, division quizzes use direct calculation
}

impl Operation {
    fn symbol(&self) -> &'static str {
        match self {
            Operation::Add => "+",
            Operation::Subtract => "-",
            Operation::Multiply => "*",
            Operation::Divide => "/",
        }
    }

    fn name(&self) -> &'static str {
        match self {
            Operation::Add => "add",
            Operation::Subtract => "sub",
            Operation::Multiply => "mul",
            Operation::Divide => "div",
        }
    }
}

/// A math quiz supporting multiple difficulty levels
pub struct MathQuiz {
    id: String,
    question: String,
    correct_answer: String,
    options: Vec<String>,
    quiz_type: MathQuizType,
}

impl MathQuiz {
    pub fn new(quiz_type: MathQuizType) -> Self {
        match quiz_type {
            MathQuizType::SimpleAddSub => Self::generate_simple_add_sub(),
            MathQuizType::AdvancedAddSub => Self::generate_advanced_add_sub(),
            MathQuizType::AddSubMultiply => Self::generate_add_sub_multiply(),
            MathQuizType::Division => Self::generate_division(),
        }
    }

    /// Simple addition/subtraction: 1-99, single operation
    fn generate_simple_add_sub() -> Self {
        let operation = if random_bool() {
            Operation::Add
        } else {
            Operation::Subtract
        };

        let (num1, num2) = match operation {
            Operation::Add => {
                let a = random_range(1, 99);
                let b = random_range(1, 99);
                (a, b)
            }
            Operation::Subtract => {
                let a = random_range(2, 99);
                let b = random_range(1, a);
                (a, b)
            }
            _ => unreachable!(),
        };

        let correct = match operation {
            Operation::Add => num1 + num2,
            Operation::Subtract => num1 - num2,
            _ => unreachable!(),
        };

        let id = format!("math_simple_{}_{}_{}",  operation.name(), num1, num2);
        let question = format!("What is {} {} {}?", num1, operation.symbol(), num2);
        let correct_answer = correct.to_string();

        let wrong_answers = generate_wrong_answers(correct, 10);
        let mut options: Vec<String> = wrong_answers.into_iter().map(|n| n.to_string()).collect();
        options.push(correct_answer.clone());
        shuffle(&mut options);

        Self {
            id,
            question,
            correct_answer,
            options,
            quiz_type: MathQuizType::SimpleAddSub,
        }
    }

    /// Advanced addition/subtraction: 100-999, 2-3 terms
    fn generate_advanced_add_sub() -> Self {
        let term_count = if random_bool() { 2 } else { 3 };

        let mut nums = Vec::with_capacity(term_count);
        let mut ops = Vec::with_capacity(term_count - 1);

        // First number
        nums.push(random_range(100, 999));

        // Generate remaining terms and operations
        for _ in 1..term_count {
            let op = if random_bool() { Operation::Add } else { Operation::Subtract };
            ops.push(op);
            nums.push(random_range(100, 500));
        }

        // Calculate result and fix operations if needed to avoid negative results
        let mut result = nums[0];
        for i in 0..ops.len() {
            let operand = nums[i + 1];
            match ops[i] {
                Operation::Subtract if operand > result => {
                    // Switch to add to avoid negative
                    ops[i] = Operation::Add;
                    result += operand;
                }
                Operation::Subtract => {
                    result -= operand;
                }
                Operation::Add => {
                    result += operand;
                }
                _ => unreachable!(),
            }
        }

        // Build question string
        let mut question = format!("What is {}", nums[0]);
        let mut id = format!("math_adv_{}", nums[0]);
        for (i, &op) in ops.iter().enumerate() {
            question.push_str(&format!(" {} {}", op.symbol(), nums[i + 1]));
            id.push_str(&format!("_{}_{}", op.name(), nums[i + 1]));
        }
        question.push('?');

        let correct_answer = result.to_string();
        let wrong_answers = generate_wrong_answers(result, 50);
        let mut options: Vec<String> = wrong_answers.into_iter().map(|n| n.to_string()).collect();
        options.push(correct_answer.clone());
        shuffle(&mut options);

        Self {
            id,
            question,
            correct_answer,
            options,
            quiz_type: MathQuizType::AdvancedAddSub,
        }
    }

    /// Mixed addition/subtraction/multiplication
    fn generate_add_sub_multiply() -> Self {
        // Randomly choose operation
        let op_choice = random_range(0, 2);
        let operation = match op_choice {
            0 => Operation::Add,
            1 => Operation::Subtract,
            _ => Operation::Multiply,
        };

        let (num1, num2, correct) = match operation {
            Operation::Multiply => {
                // Smaller numbers for multiplication (2-12)
                let a = random_range(2, 12);
                let b = random_range(2, 12);
                (a, b, a * b)
            }
            Operation::Add => {
                let a = random_range(1, 99);
                let b = random_range(1, 99);
                (a, b, a + b)
            }
            Operation::Subtract => {
                let a = random_range(2, 99);
                let b = random_range(1, a);
                (a, b, a - b)
            }
            _ => unreachable!(),
        };

        let id = format!("math_mixed_{}_{}_{}",  operation.name(), num1, num2);
        let question = format!("What is {} {} {}?", num1, operation.symbol(), num2);
        let correct_answer = correct.to_string();

        let offset = if operation == Operation::Multiply { 20 } else { 10 };
        let wrong_answers = generate_wrong_answers(correct, offset);
        let mut options: Vec<String> = wrong_answers.into_iter().map(|n| n.to_string()).collect();
        options.push(correct_answer.clone());
        shuffle(&mut options);

        Self {
            id,
            question,
            correct_answer,
            options,
            quiz_type: MathQuizType::AddSubMultiply,
        }
    }

    /// Division with no remainders
    fn generate_division() -> Self {
        // Generate quotient and divisor first, then calculate dividend
        let divisor = random_range(2, 12);
        let quotient = random_range(2, 20);
        let dividend = divisor * quotient;

        let id = format!("math_div_{}_{}", dividend, divisor);
        let question = format!("What is {} / {}?", dividend, divisor);
        let correct_answer = quotient.to_string();

        let wrong_answers = generate_wrong_answers(quotient, 5);
        let mut options: Vec<String> = wrong_answers.into_iter().map(|n| n.to_string()).collect();
        options.push(correct_answer.clone());
        shuffle(&mut options);

        Self {
            id,
            question,
            correct_answer,
            options,
            quiz_type: MathQuizType::Division,
        }
    }
}

impl Quiz for MathQuiz {
    fn id(&self) -> &str {
        &self.id
    }

    fn question(&self) -> &str {
        &self.question
    }

    fn options(&self) -> Vec<String> {
        self.options.clone()
    }

    fn check_answer(&self, answer: &str) -> bool {
        answer == self.correct_answer
    }

    fn category(&self) -> &str {
        match self.quiz_type {
            MathQuizType::SimpleAddSub => "math_simple",
            MathQuizType::AdvancedAddSub => "math_advanced",
            MathQuizType::AddSubMultiply => "math_multiply",
            MathQuizType::Division => "math_division",
        }
    }

    fn correct_answer(&self) -> &str {
        &self.correct_answer
    }
}

/// Generate 3 plausible wrong answers with scaled offsets
fn generate_wrong_answers(correct: i32, max_offset: i32) -> Vec<i32> {
    let mut wrong = Vec::with_capacity(3);

    // 1. Off by small amount (scaled to max_offset)
    let small_off = (max_offset / 10).max(1);
    let off_by_small = if random_bool() {
        correct + small_off
    } else {
        (correct - small_off).max(1)
    };
    wrong.push(off_by_small);

    // 2. Off by larger amount
    let large_off = max_offset;
    let off_by_large = if random_bool() {
        correct + large_off
    } else {
        (correct - large_off).max(1)
    };
    // Ensure it's different from the first wrong answer
    let off_by_large = if off_by_large == off_by_small || off_by_large == correct {
        correct + large_off
    } else {
        off_by_large
    };
    wrong.push(off_by_large);

    // 3. Random offset in range
    let mut attempts = 0;
    let mut off_random;
    loop {
        let random_offset = random_range(-(max_offset - 1), max_offset - 1);
        let random_offset = if random_offset == 0 { 1 } else { random_offset };
        off_random = (correct + random_offset).max(1);

        if off_random != correct && !wrong.contains(&off_random) {
            break;
        }
        attempts += 1;
        if attempts > 10 {
            // Fallback: just pick something different
            off_random = correct + max_offset + 1;
            break;
        }
    }
    wrong.push(off_random);

    wrong
}

/// Generate a random number in range [min, max]
fn random_range(min: i32, max: i32) -> i32 {
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos() as u64;

    // Simple LCG for variety
    let random = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
    let range = (max - min + 1) as u64;
    min + (random % range) as i32
}

/// Generate a random boolean
fn random_bool() -> bool {
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos() as u64;
    seed % 2 == 0
}

/// Shuffle a vector in place using Fisher-Yates
fn shuffle<T>(vec: &mut Vec<T>) {
    let len = vec.len();
    for i in (1..len).rev() {
        let j = (SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos() as usize)
            % (i + 1);
        vec.swap(i, j);
    }
}

/// Generator functions for the quiz registry

pub fn generate_simple_add_sub_quiz() -> Box<dyn Quiz> {
    Box::new(MathQuiz::new(MathQuizType::SimpleAddSub))
}

pub fn generate_advanced_add_sub_quiz() -> Box<dyn Quiz> {
    Box::new(MathQuiz::new(MathQuizType::AdvancedAddSub))
}

pub fn generate_add_sub_multiply_quiz() -> Box<dyn Quiz> {
    Box::new(MathQuiz::new(MathQuizType::AddSubMultiply))
}

pub fn generate_division_quiz() -> Box<dyn Quiz> {
    Box::new(MathQuiz::new(MathQuizType::Division))
}
