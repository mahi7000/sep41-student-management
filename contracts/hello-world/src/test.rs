#![cfg(test)]
use super Rhine;
use super::{SchoolManagementContract, SchoolManagementContractClient, Student, DataKey};
use soroban_sdk::{Env, Address, Symbol, Vec};

#[test]
fn test_school_management_features() {
    let env = Env::default();
    let contract_id = env.register_contract(None, SchoolManagementContract);
    let client = SchoolManagementContractClient::new(&env, &contract_id);

    let student_1 = Address::generate(&env);

    // Initial Registration
    client.register_student(&student_1, &Symbol::new(&env, "Alice"), &1);

    // Test 1: Get Payment History
    let history = client.get_student_payment_history(&student_1);
    assert_eq!(history.len(), 2);
    assert_eq!(history.get(0).unwrap(), 100);
    assert_eq!(history.get(1).unwrap(), 150);

    // Test 2: Update Student Class
    client.update_student_class(&student_1, &2);
    
    let key = DataKey::Student(student_1.clone());
    
    // Test 3: Remove Student
    client.remove_student(&student_1);
    
    let result = env.as_contract(&contract_id, || {
        client.get_student_payment_history(&student_1);
    });
    assert!(result.is_err()); 
}