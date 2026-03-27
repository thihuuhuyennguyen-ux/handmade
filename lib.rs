#![no_std]
use soroban_sdk::{contract, contractimpl, symbol_short, Env, String, Symbol};

const GREETING_KEY: Symbol = symbol_short!("GREET");

#[contract]
pub struct Contract;

#[contractimpl]
impl Contract {
    pub fn set_greeting(env: Env, new_greeting: String) {
        env.storage().instance().set(&GREETING_KEY, &new_greeting);
    }

    pub fn get_greeting(env: Env) -> String {
        env.storage()
            .instance()
            .get(&GREETING_KEY)
            .unwrap_or(String::from_str(&env, "No greeting yet!"))
    }
}
const StellarSdk = require('stellar-sdk');

// 1. Khởi tạo server Testnet
const server = new StellarSdk.Server('https://horizon-testnet.stellar.org');

async function createHandmadeToken() {
    // Giả sử bạn đã có cặp khóa của người phát hành (Issuer) và người phân phối (Distributor)
    const issuerKeypair = StellarSdk.Keypair.fromSecret('S-YOUR-ISSUER-SECRET');
    const distributorKeypair = StellarSdk.Keypair.fromSecret('S-YOUR-DISTRIBUTOR-SECRET');

    // 2. Định nghĩa Token (Asset) - Tên là ORIGINI
    const originiBag = new StellarSdk.Asset('ORIGINI', issuerKeypair.publicKey());

    try {
        const account = await server.loadAccount(distributorKeypair.publicKey());

        // 3. Tạo giao dịch thiết lập Trustline và Chuyển Token
        const transaction = new StellarSdk.TransactionBuilder(account, { fee: StellarSdk.BASE_FEE })
            .addOperation(StellarSdk.Operation.changeTrust({
                asset: originiBag,
                limit: '1000' // Giới hạn 1000 túi
            }))
            .addOperation(StellarSdk.Operation.payment({
                destination: distributorKeypair.publicKey(),
                asset: originiBag,
                amount: '50', // Phát hành 50 túi đầu tiên vào kho phân phối
                source: issuerKeypair.publicKey()
            }))
            .setNetworkPassphrase(StellarSdk.Networks.TESTNET)
            .setTimeout(30)
            .build();

        // Ký xác nhận bởi cả 2 bên
        transaction.sign(issuerKeypair);
        transaction.sign(distributorKeypair);

        const result = await server.submitTransaction(transaction);
        console.log('Thành công! Token túi xách đã được tạo:', result._links.transaction.href);
    } catch (e) {
        console.error('Lỗi rồi:', e.response.data.extras.result_codes);
    }
}

createHandmadeToken();
