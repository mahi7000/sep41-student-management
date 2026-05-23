# Student Management System Smart Contract

A Soroban smart contract implemented on the Stellar blockchain network handling school and student metadata alterations. 

## Deployed Contract Information

- **Network:** Stellar Testnet
- **Deployer Identity Public Key:** `GD4CDWH7CMAGU5YKXKBMEX4QNSCEV4Y62P6KIBCVWQERWYFRXR3G5OCR`
- **WASM Bytecode Hash:** `89dac378a1b893b5f7cbfb5038ca6e453a9a389cd29c2b0c8740d61a4e2c7488`
- **Contract ID:** `CCANHAHUNAWDOYNH37Y5UPYVQBF3I35E2GQKWRQYJEJ2C77CSFLWK2TM`
- **Stellar Laboratory Link:** [View on Stellar Lab](https://lab.stellar.org/r/testnet/contract/CCANHAHUNAWDOYNH37Y5UPYVQBF3I35E2GQKWRQYJEJ2C77CSFLWK2TM)

---

## Implemented Core Features

The contract implements the following management functions:
1. **Update Student Class (`update_student_class`):** Allows modifying a registered student's current enrollment class ID.
2. **Get Student Payment History (`get_student_payment_history`):** Retrieves an array of historical raw payments stored chronologically on-chain for the specific student address mapping.
3. **Remove Student (`remove_student`):** Erases a student instance record directly from Soroban persistent ledger storage blocks.

---

## Project Structure

```text
├── contracts/
│   └── hello-world/
│       ├── src/
│       │   ├── lib.rs     # Core contract logic & functions
│       │   └── test.rs    # Automated test cases
│       └── Cargo.toml     # Dependencies and configuration
├── target/                # Compiled WASM artifacts
└── README.md              # Documentation