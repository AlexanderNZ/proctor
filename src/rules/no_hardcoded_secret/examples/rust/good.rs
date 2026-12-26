// Code that C15 no-hardcoded-secret must not flag: the near misses of each filter, of the name test
// and of the places, and the code behind a test attribute. The values that would be flagged are
// invented and of low entropy.
// This file is test data: it is not compiled.

// Filter 1: no letter or digit.
const N1_PASSWORD: &str = "";
const N2_PASSWORD: &str = "   ";
const N3_PASSWORD: &str = "****";
const N4_PASSWORD: &str = "...";

// Filter 2: a space, so a label, a message or a prompt.
const N5_PASSWORD: &str = "Enter the password again";
const N6_TOKEN: &str = "Shown once per session";
const N7_TOKEN: &str = r"Shown once";
const N8_TOKEN: &str = r#"Shown "once""#;

// Filter 3: a name, a key or a label, in any case and script.
const N9_PASSWORD: &str = "password";
const N10_PASSWORD: &str = "Password";
const N11_PASSWORD: &str = "PASSWORD";
const N12_PASSWORD: &str = "accessToken";
const N13_API_KEY: &str = "ApiKey";
const N14_PASSWORD: &str = "Passwort";
const N15_PASSWORD: &str = "Contraseña";
const N16_PASSWORD: &str = "パスワード";
const N17_PASSWORD: &str = "Required";
const N18_PASSWORD: &str = "Password:";
const N19_PASSWORD: &str = "Password*";
const N20_PASSWORD: &str = "N/A";
const N21_PASSWORD: &str = "password.required";
const N22_SECRET_KEY: &str = "aws.s3.secret-key";
const N23_CLIENT_SECRET: &str = "spring.security.oauth2.client.registration.google.client-secret";
const N24_ACCESS_TOKEN: &str = "@accessToken";
const N25_TOKEN: &str = "@MyApp:token";
const N26_TOKEN: &str = "refresh_token:";
const N27_PASSWORD: &str = "auth:password";
const N28_TOKEN: &str = "urn:ietf:params:oauth:token-type:access_token";

// Filter 4: the name of an environment variable.
const N29_PASSWORD: &str = "DB_PASSWORD";
const N30_SECRET_KEY: &str = "S3_SECRET_KEY";

// Filter 5: a placeholder wrapper, or a variable reference with nothing in it but a name.
const N31_PASSWORD: &str = "${db.password}";
const N32_PASSWORD: &str = "${db.password:}";
const N33_TOKEN: &str = "{{token}}";
const N34_PASSWORD: &str = "#{password}";
const N35_PASSWORD: &str = "$(DbPassword)";
const N36_PASSWORD: &str = "$DB_PASSWORD";
const N37_TOKEN: &str = "<token>";
const N38_TOKEN: &str = "{token}";
const N39_PASSWORD: &str = "%PASSWORD%";

// Filter 6: one filler.
const N40_PASSWORD: &str = "xxxx";
const N41_PASSWORD: &str = "XXXXXXXX";
const N42_TOKEN: &str = "00000000-0000-0000-0000-000000000000";

// Filter 7: a value word that says the value is not real.
const N43_PASSWORD: &str = "changeme";
const N44_API_KEY: &str = "your-api-key-1";
const N45_API_KEY: &str = "test_key_1";
const N46_API_KEY: &str = "fakeKey99";
const N47_PASSWORD: &str = "dummy";
const N48_TOKEN: &str = "sample-token-1";
const N49_TOKEN: &str = "placeholder";
const N50_PASSWORD: &str = "example123";
const N51_PASSWORD: &str = "mockPassword1";
const N52_PASSWORD: &str = "stub-1";
const N53_PASSWORD: &str = "redacted";

// Filter 8: a URL with no @, or a path.
const N54_TOKEN: &str = "https://auth.example.org/oauth/token";
const N55_TOKEN: &str = "/oauth/token";
const N56_TOKEN: &str = "./auth/token-1";

// A name whose last word is not one of the words: the words before it say which noun it is.
const PASSWORD_LABEL: &str = "aaaa1111bbbb2222";
const PASSWORD_FIELD: &str = "aaaa1111bbbb2222";
const PASSWORD_MIN_LENGTH: &str = "aaaa1111bbbb2222";
const API_KEY_HEADER: &str = "aaaa1111bbbb2222";
const KEY_ID: &str = "aaaa1111bbbb2222";
const TOKEN_KEY: &str = "aaaa1111bbbb2222";
const CACHE_KEY: &str = "aaaa1111bbbb2222";
const TOKEN_TYPE: &str = "aaaa1111bbbb2222";
const SECRET_NAME: &str = "aaaa1111bbbb2222";
const PASSWORD_ENV: &str = "aaaa1111bbbb2222";
const CREDENTIALS: &str = "aaaa1111bbbb2222";
const KEY: &str = "aaaa1111bbbb2222";
const DB_PASS: &str = "aaaa1111bbbb2222";
const DBPASSWORD: &str = "aaaa1111bbbb2222";
const PASSWORD_BYTES: &[u8] = b"aaaa1111bbbb2222";

// A value that is not a literal.
fn not_literals(prefix: &str) {
    let password = std::env::var("DB_PASSWORD");
    let api_key = format!("{prefix}-aaaa1111");
    let token = prefix.to_string() + "aaaa1111bbbb2222";
    let secret = concat!("aaaa", "1111bbbb2222");
    let client_secret = lookup("aaaa1111bbbb2222");
    let access_token = std::env::var("ACCESS_TOKEN").unwrap_or_default();
    let passphrase = settings.get("aaaa1111bbbb2222").unwrap_or(prefix);
    let empty_password = std::env::var("PASSWORD").unwrap_or("".to_string());
}

// A place that is not a name given a value.
fn other_places(config: &mut Config) {
    config.set_user("aaaa1111bbbb2222");
    config.set_token("aaaa1111bbbb2222", 3);
    config.get_token("aaaa1111bbbb2222");
    let user = std::env::var("USER").unwrap_or("aaaa1111bbbb2222".to_string());
    let name = Config { user: "aaaa1111bbbb2222".into() };
    if password == "aaaa1111bbbb2222" {
        return;
    }
    let connection = connect(url, "sa", "aaaa1111bbbb2222");
    let credentials = Credentials::builder().password("aaaa1111bbbb2222").build();
    let more = vec!["aaaa1111bbbb2222"];
}

// Code behind a test attribute is test code: the attribute can be one of several before the item.
#[cfg(test)]
mod tests {
    const PASSWORD: &str = "aaaa1111bbbb2222";

    fn helper() {
        let secret = "aaaa1111bbbb2222";
    }
}

#[cfg(test)]
#[allow(dead_code)]
mod tests_with_an_allow {
    const API_KEY: &str = "aaaa1111bbbb2222";
}

#[allow(dead_code)]
#[cfg(test)]
mod tests_with_the_allow_first {
    const API_KEY: &str = "aaaa1111bbbb2222";
}

#[cfg(test)]
/// A doc comment between the attribute and the item.
#[allow(dead_code)]
// A line comment too.
mod tests_with_comments_between {
    const API_KEY: &str = "aaaa1111bbbb2222";
}

#[test]
fn a_test() {
    let password = "aaaa1111bbbb2222";
}

#[tokio::test]
async fn a_tokio_test() {
    let token = "aaaa1111bbbb2222";
}

#[async_std::test]
async fn an_async_std_test() {
    let token = "aaaa1111bbbb2222";
}

#[tokio::test(flavor = "multi_thread")]
async fn a_tokio_test_with_arguments() {
    let token = "aaaa1111bbbb2222";
}

#[rstest]
fn a_rstest(#[case] value: u32) {
    let token = "aaaa1111bbbb2222";
}

#[test_case(1)]
#[test_case(2)]
fn a_test_case(value: u32) {
    let token = "aaaa1111bbbb2222";
}

#[cfg(all(test, unix))]
fn a_unix_test_helper() {
    let token = "aaaa1111bbbb2222";
}

#[cfg(any(test, feature = "fixtures"))]
const FIXTURE_TOKEN: &str = "aaaa1111bbbb2222";

#[cfg(test)]
impl Config {
    fn fake() -> Self {
        Config { password: "aaaa1111bbbb2222".into() }
    }
}

// The private key form needs the header, a line of key and the footer. A header alone is how code
// that reads a key from the environment strips it. A public key and a certificate are not private
// keys.
const PEM_HEADER: &str = "-----BEGIN RSA PRIVATE KEY-----";
const PEM_HEADER_AND_BREAK: &str = "-----BEGIN PRIVATE KEY-----\n";
const PEM_FOOTER: &str = "\n-----END PRIVATE KEY-----\n";
const EMPTY_KEY: &str = "-----BEGIN PRIVATE KEY-----\n-----END PRIVATE KEY-----\n";
const PUBLIC_KEY: &str = "-----BEGIN PUBLIC KEY-----\naaaa1111bbbb2222\n-----END PUBLIC KEY-----\n";
const CERTIFICATE: &str = r"-----BEGIN CERTIFICATE-----\naaaa1111bbbb2222\n-----END CERTIFICATE-----\n";

fn strip(pem: &str) -> String {
    pem.replace("-----BEGIN PRIVATE KEY-----", "").replace("-----END PRIVATE KEY-----", "")
}

// The header form needs a credential of 16 characters or more with a letter and a digit, and no
// filler or word that says it is not real.
const SCHEME: &str = "Bearer ";
const BASIC_SCHEME: &str = "Basic ";
const PLACEHOLDER_HEADER: &str = "Bearer <token>";
const WRAPPER_HEADER: &str = "Bearer {token}";
const VARIABLE_HEADER: &str = "Bearer ${token}";
const SHORT_CREDENTIAL: &str = "Bearer aaaaaaaaaaaaaa1";
const NO_DIGIT: &str = "Bearer aaaabbbbccccdddd";
const NO_LETTER: &str = "Bearer 1111222233334444";
const DASHES: &str = "Bearer 0000-0000-0000-0000";
const SAMPLE_HEADER: &str = "Bearer sample-aaaa1111bbbb2222";
const YOUR_HEADER: &str = "Bearer your-aaaa1111bbbb2222";
const SPACED: &str = "Bearer aaaa1111bbbb2222 and more";
const NOT_A_SCHEME: &str = "Bearers aaaa1111bbbb2222";
const BASIC_WORD: &str = "Basically aaaa1111bbbb2222";

fn formatted(token: &str) -> String {
    format!("Bearer {token}")
}

// A field called `example` or `examples` documents a sample header.
fn documented() -> Header {
    Header { name: "Authorization", example: "Bearer aaaa1111bbbb2222" }
}

fn documented_many() -> Header {
    Header { name: "Authorization", examples: "Basic dXNlcjpwYXNzMTIzNDU2Nzg=" }
}

// The attribute of an API documentation macro, with `example = ".."`.
#[param(name = "Authorization", example = "Bearer aaaa1111bbbb2222")]
fn documented_by_attribute() {}

// Test code is skipped for each form.
#[cfg(test)]
mod header_tests {
    const PEM: &str = "-----BEGIN PRIVATE KEY-----\naaaa1111bbbb2222\n-----END PRIVATE KEY-----\n";
    const AUTHORIZATION: &str = "Bearer aaaa1111bbbb2222";
}

#[tokio::test]
async fn sends_a_header() {
    let pem = "-----BEGIN PRIVATE KEY-----\naaaa1111bbbb2222\n-----END PRIVATE KEY-----\n";
    send("Bearer aaaa1111bbbb2222");
}
