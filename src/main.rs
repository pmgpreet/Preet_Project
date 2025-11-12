use std::error::Error;
use std::fs::File;
use std::io;
use csv::Reader;
use serde::Deserialize;
#[derive(Debug,Deserialize)]
//Course uses serde to rename a specific column name to a certain designated attribute
struct Course {
	#[serde(rename = "Class Name")]
	class: String,
	#[serde(rename = "Credits")]
	credit: f32,
	#[serde(rename = "Grade")]
	grade: String,
}


		
fn main() -> Result<(), Box<dyn Error>> {
	//Attributes for the program
	let filename = "C:/Users/Preet/projects/rustProject/src/class.csv";
	let file = File::open(filename)?;
	let mut rdr = Reader::from_reader(file);
	let mut courses: Vec<Course> = Vec::new();
	let mut totalCred_Count:f32 = 0.0;
	let mut master_gpa:f32=0.0;
	let mut single_gpa:f32=0.0;
	let mut gpa:f32=0.0;
	let mut count:f32=0.0;
	
	
	

	//loop to deserialize the csv values basically pushing raw values into the courses vector
	for result in rdr.deserialize(){
		let course: Course = result?;
		courses.push(course);
		
	}
	//loop to go through the vector, I used this loop to calculate the total credits, and gpa
	for course in courses {
		println!("{:?}", course);
		totalCred_Count += course.credit;
		let mut single_gpa=  match course.grade.as_str(){
			"A"=> 4.0,
			"A-" => 3.7,
			"B+" => 3.4,
			"B" => 3.0,
			"B-" => 2.7,
			"C+" => 2.4,
			"C" => 2.0,
			"C-" => 1.7,
			"D" => 1.0,
			"F" => 0.0,
			_ => {
				eprintln!("Warning: Unrecognized base grade '{}' for course '{}', skipping calculation for this course,",course.grade,course.class);
				0.0
			}
			
		};
		master_gpa += single_gpa;
		count+=1.0;
		
	}
	println!("Would you like to know how many credits you are taking?(yes,no): ");
	let mut user_inpt = String::new();
	io::stdin().read_line(&mut user_inpt).expect("Failed to read line");
	match user_inpt.trim().to_lowercase().as_str(){
		"yes" => println!("Total Credits Taken so far: {}",totalCred_Count),
		"no"=> println!("Skipping credit display."),
		_ => println!("Unrecognized response {}, program terminating", totalCred_Count),
	}
		
	//Instead of using total credit count I used the count of each calss and divided the master gpa/count.
	gpa = master_gpa / count;
	println!("Would you like to know your GPA?(yes,no): ");
	let mut user_gpa = String::new();
	io::stdin().read_line(&mut user_gpa).expect("Failed to read line");

	let user_gpa = user_gpa.trim().to_lowercase();
	match user_gpa.trim().to_lowercase().as_str(){
		"yes"=> println!("Your final GPA for the classes you entered is {}", gpa),
		"no"=> println!("The program is terminated!"),
		_ => println!("Unrecognized response {}, program terminating", gpa),
	}
	

	Ok(())
}
		


