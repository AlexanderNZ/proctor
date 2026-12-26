// Code that C15 no-hardcoded-secret must flag. Each flagged line ends with the expect marker. The
// finding starts at the string literal, so the marker is on the line where the literal starts. The
// values are invented, of low entropy, and in no format of a provider.
// This file is test data: it is not compiled.

// A const and a static.
const DB_PASSWORD: &str = "hunter2"; // proctor: expect
static API_KEY: &str = "0a0a0a0a1b1b1b1b"; // proctor: expect
const ADMIN_PASSWD: &str = "aB3dE5fG"; // proctor: expect
const ADMIN_PWD: &str = "aaaa1111bbbb2222"; // proctor: expect
const KEY_PASSPHRASE: &str = "aaaa1111bbbb2222"; // proctor: expect
const CLIENT_SECRET: &str = "aaaa1111bbbb2222"; // proctor: expect
const ACCESS_TOKEN: &str = "aaaa1111bbbb2222"; // proctor: expect
const APIKEY: &str = "aaaa1111bbbb2222"; // proctor: expect
const ACCESS_KEY: &str = "aaaa1111bbbb2222"; // proctor: expect
const PRIVATE_KEY: &str = "aaaa1111bbbb2222"; // proctor: expect
const stripe_secret_key: &str = "aaaa1111bbbb2222"; // proctor: expect
const SIGNING_KEY: &str = "aaaa1111bbbb2222"; // proctor: expect
const ENCRYPTION_KEY: &str = "aaaa1111bbbb2222"; // proctor: expect
const HEX_SECRET: &str = "9f86d081884c7d659a2feaa0c55ad015"; // proctor: expect
static mut TOKEN: &str = "aaaa1111bbbb2222"; // proctor: expect

// A raw string.
const RAW_PASSWORD: &str = r"aaaa1111bbbb2222"; // proctor: expect
const HASHED_PASSWORD: &str = r#"aaaa1111bbbb2222"#; // proctor: expect

fn declarations(config: &mut Config) {
    // A let.
    let secret = "aaaa1111bbbb2222"; // proctor: expect
    let mut token: &str = "aaaa1111bbbb2222"; // proctor: expect

    // The value is wrapped once in the call that turns it into the type of the name.
    let password = "aaaa1111bbbb2222".to_string(); // proctor: expect
    let api_key = "aaaa1111bbbb2222".to_owned(); // proctor: expect
    let client_secret: String = "aaaa1111bbbb2222".into(); // proctor: expect
    let access_token = String::from("aaaa1111bbbb2222"); // proctor: expect
    let raw_token = r#"aaaa1111bbbb2222"#.to_string(); // proctor: expect

    // A field of a struct expression.
    let config = Config {
        user: "alice".into(),
        password: "aaaa1111bbbb2222".into(), // proctor: expect
        api_key: String::from("aaaa1111bbbb2222"), // proctor: expect
    };

    // An assignment, also to a field.
    token = "aaaa1111bbbb2222"; // proctor: expect
    config.password = "aaaa1111bbbb2222".to_string(); // proctor: expect
    config.db.password = "aaaa1111bbbb2222".to_owned(); // proctor: expect

    // A setter with one argument.
    config.set_token("aaaa1111bbbb2222"); // proctor: expect
    set_api_key("aaaa1111bbbb2222"); // proctor: expect
}

// A fallback is a value too.
fn fallbacks() {
    let api_key = std::env::var("API_KEY").unwrap_or("aaaa1111bbbb2222".to_string()); // proctor: expect
    let password = std::env::var("PASSWORD").unwrap_or_else(|_| "aaaa1111bbbb2222".into()); // proctor: expect
    let secret = std::env::var("SECRET").unwrap_or_else(|_| String::from("aaaa1111bbbb2222")); // proctor: expect
    let token = std::env::var("TOKEN").unwrap_or_else(|error| "aaaa1111bbbb2222".to_owned()); // proctor: expect
    let signing_key = found.unwrap_or("aaaa1111bbbb2222"); // proctor: expect
}

// A test attribute that holds `not(test)` marks code that exists outside tests.
#[cfg(not(test))]
const NOT_TEST_API_KEY: &str = "aaaa1111bbbb2222"; // proctor: expect

#[cfg(not(test))]
mod production {
    pub const TOKEN: &str = "aaaa1111bbbb2222"; // proctor: expect
}

#[cfg(feature = "test")]
const FEATURE_SECRET: &str = "aaaa1111bbbb2222"; // proctor: expect

#[derive(Debug)]
#[cfg(all(not(test), unix))]
fn unix_only() {
    let password = "aaaa1111bbbb2222"; // proctor: expect
}

// A value with a digit inside a word is not a name, a key or a label.
const CAMEL_PASSWORD: &str = "aB3dE5fG"; // proctor: expect
const DASHED_TOKEN: &str = "abc-1"; // proctor: expect
const UPPER_SECRET: &str = "ABCDEF123456"; // proctor: expect

// A test attribute does not reach what follows its own item.
#[cfg(test)]
fn only_in_tests() {}

fn after_test_item() {
    let secret = "aaaa1111bbbb2222"; // proctor: expect
}
