#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Env, Address, Vec, map, Symbol};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Student {
    pub name: Symbol,
    pub class_id: u32,
    pub payment_history: Vec<u64>, // Stores payment amounts or timestamps
}

#[contracttype]
pub enum DataKey {
    Student(Address),
}

#[contract]
pub struct SchoolManagementContract;

#[contractimpl]
impl SchoolManagementContract {

    // 1. Update student class
    pub fn update_student_class(env: Env, student_addr: Address, new_class_id: u32) {
        
        let key = DataKey::Student(student_addr.clone());
        if let Some(mut student) = env.storage().persistent().get::<DataKey, Student>(&key) {
            student.class_id = new_class_id;
            env.storage().persistent().set(&key, &student);
        } else {
            panic!("Student record not found");
        }
    }

    // 2. Get student payment history
    pub fn get_student_payment_history(env: Env, student_addr: Address) -> Vec<u64> {
        let key = DataKey::Student(student_addr);
        if let Some(student) = env.storage().persistent().get::<DataKey, Student>(&key) {
            student.payment_history
        } else {
            panic!("Student record not found");
        }
    }

    // 3. Remove student
    pub fn remove_student(env: Env, student_addr: Address) {
        let key = DataKey::Student(student_addr);
        if env.storage().persistent().has(&key) {
            env.storage().persistent().remove(&key);
        } else {
            panic!("Student record does not exist");
        }
    }

    // Helper to register student for testing setup
    pub fn register_student(env: Env, student_addr: Address, name: Symbol, class_id: u32) {
        let key = DataKey::Student(student_addr);
        let mut payment_history = Vec::new(&env);
        payment_history.push_back(100); // Initial deposit example
        payment_history.push_back(150);
        
        let student = Student { name, class_id, payment_history };
        env.storage().persistent().set(&key, &student);
    }
}