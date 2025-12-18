use std::{collections::HashMap, io};

/* 
    https://doc.rust-lang.org/book/ch08-03-hash-maps.html
    
    Using a hash map and vectors, create a text interface to allow a user to add employee names to a department in a company; for example, “Add Sally to Engineering” or “Add Amir to Sales.” Then let the user retrieve a list of all people in a department or all people in the company by department, sorted alphabetically.
*/
fn main() {
    let mut employees_map: HashMap<String, String> = HashMap::new();
    
    loop {
        println!("\nEMPLOYEES MANAGEMENT\n > Add a new employee:        add employee name to department\n > List all by department:    list\n > Exit:                      exit");
        
        let mut user_input = String::new();
        io::stdin().read_line(& mut user_input).expect("Failed to read input");

        if user_input.find("list") != None {
            println!("\nREGISTERED EMPLOYEES:");
            
            // Display alphabetically sorted
            let mut sorted_keys: Vec<_> = employees_map.keys().collect();
            sorted_keys.sort();
            
            for name in sorted_keys {
                if let Some(department) = employees_map.get(name) {
                    println!(" {} - {}", name, department);
                }
            }
        }
        else if user_input.find("add ") != None && user_input.find(" to ") != None {
            let input_elements: Vec<&str> = user_input.splitn(2, " to ").collect();
            let employee_name: Vec<&str> = input_elements[0].splitn(2, "add ").collect();
            let employee_name = String::from(employee_name[1]);
            
            employees_map.insert(
                String::from(employee_name).to_lowercase(), 
                String::from(input_elements[1].trim_end().to_lowercase())
            );
        }

        if user_input.trim().trim_end() == "exit" {break}; 

    }
}