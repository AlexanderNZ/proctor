// Code that C15 no-hardcoded-secret must not flag: the near misses of each filter, of the name test
// and of the places. The values that would be flagged are invented and of low entropy.
// This file is test data: it is not compiled.

// Filter 1: no letter or digit.
const n1Password = "";
const n2Password = "   ";
const n3Password = "****";
const n4Password = "...";

// Filter 2: a space, so a label, a message or a prompt.
const n5Password = "Enter the password again";
const n6Token = 'Shown once per session';
const n7Token = `Shown once`;

// Filter 3: a name, a key or a label, in any case and script.
const n8Password = "password";
const n9Password = 'Password';
const n10Password = "PASSWORD";
const n11Password = "accessToken";
const n12ApiKey = "ApiKey";
const n13Password = "Passwort";
const n14Password = 'Contraseña';
const n15Password = "パスワード";
const n16Password = "Required";
const n17Password = 'Password:';
const n18Password = "Password*";
const n19Password = "N/A";
const n20Password = "password.required";
const n21SecretKey = "aws.s3.secret-key";
const n22ClientSecret = "spring.security.oauth2.client.registration.google.client-secret";
const n23AccessToken = "@accessToken";
const n24Token = "@MyApp:token";
const n25Token = "refresh_token:";
const n26Password = "auth:password";
const n27Token = "urn:ietf:params:oauth:token-type:access_token";

// Filter 4: the name of an environment variable.
const n28Password = "DB_PASSWORD";
const n29SecretKey = "S3_SECRET_KEY";

// Filter 5: a placeholder wrapper, or a variable reference with nothing in it but a name.
const n30Password = "${db.password}";
const n31Password = "${db.password:}";
const n32Token = "{{token}}";
const n33Password = "#{password}";
const n34Password = "$(DbPassword)";
const n35Password = "$DB_PASSWORD";
const n36Token = "<token>";
const n37Token = "{token}";
const n38Password = "%PASSWORD%";

// Filter 6: one filler.
const n39Password = "xxxx";
const n40Password = "XXXXXXXX";
const n41Token = "00000000-0000-0000-0000-000000000000";

// Filter 7: a value word that says the value is not real.
const n42Password = "changeme";
const n43ApiKey = "your-api-key-1";
const n44ApiKey = "test_key_1";
const n45ApiKey = "fakeKey99";
const n46Password = "dummy";
const n47Token = "sample-token-1";
const n48Token = "placeholder";
const n49Password = "example123";
const n50Password = "mockPassword1";
const n51Password = "stub-1";
const n52Password = "redacted";

// Filter 8: a URL with no @, or a path.
const n53Token = "https://auth.example.org/oauth/token";
const n54Token = "/oauth/token";
const n55Token = "./auth/token-1";

// A locale object: the value is a label.
const messages = { password: 'Password', token: "Token", "api-key": 'ApiKey', secret: `Secret` };

// A name whose last word is not one of the words: the words before it say which noun it is.
const passwordLabel = "aaaa1111bbbb2222";
const passwordField = "aaaa1111bbbb2222";
const passwordHint = "aaaa1111bbbb2222";
const PASSWORD_MIN_LENGTH = "aaaa1111bbbb2222";
const apiKeyHeader = "aaaa1111bbbb2222";
const keyId = "aaaa1111bbbb2222";
const TOKEN_KEY = "aaaa1111bbbb2222";
const cacheKey = "aaaa1111bbbb2222";
const tokenType = "aaaa1111bbbb2222";
const tokenUrl = "aaaa1111bbbb2222";
const secretName = "aaaa1111bbbb2222";
const secretArn = "aaaa1111bbbb2222";
const PASSWORD_ENV = "aaaa1111bbbb2222";
const key = "aaaa1111bbbb2222";
const dbPass = "aaaa1111bbbb2222";
const passWord = "aaaa1111bbbb2222";
const DBPASSWORD = "aaaa1111bbbb2222";
fetch(url, { credentials: 'include' });
const request = { credentials: "aaaa1111bbbb2222", key: "aaaa1111bbbb2222", cacheKey: "aaaa1111bbbb2222" };

// A value that is not a literal.
function notLiterals(prefix: string, config: Config) {
    const password = process.env.DB_PASSWORD;
    const apiKey = prefix + "aaaa1111bbbb2222";
    const token = "aaaa" + "1111bbbb2222";
    const secret = `${prefix}-aaaa1111`;
    const clientSecret = config.get("aaaa1111bbbb2222");
    const accessToken = process.env.ACCESS_TOKEN || "";
    const passphrase = process.env.PASSPHRASE ?? undefined;
    const privateKey = lookup("aaaa1111bbbb2222") || other;
    const signingKey = "aaaa1111bbbb2222" || process.env.SIGNING_KEY;
}

// A place that is not a name given a value.
function otherPlaces(config: Config) {
    config.setUser("aaaa1111bbbb2222");
    config.setToken("aaaa1111bbbb2222", 3);
    config.getToken("aaaa1111bbbb2222");
    password += "aaaa1111bbbb2222";
    if (password === "aaaa1111bbbb2222") {
        return;
    }
    const connection = connect(url, "sa", "aaaa1111bbbb2222");
    const settings = new Map([["password", "aaaa1111bbbb2222"]]);
    const user = { name: "aaaa1111bbbb2222" };
    obj["password"] = "aaaa1111bbbb2222";
    const name = process.env.NAME || "aaaa1111bbbb2222";
    const tokens = ["aaaa1111bbbb2222"];
    const { password: renamed = "aaaa1111bbbb2222" } = config;
}

// The private key form needs the header, a line of key and the footer. A header alone is how code
// that reads a key from the environment strips it. A public key and a certificate are not private
// keys.
const PEM_HEADER = "-----BEGIN RSA PRIVATE KEY-----";
const PEM_HEADER_AND_BREAK = "-----BEGIN PRIVATE KEY-----\n";
const PEM_FOOTER = "\n-----END PRIVATE KEY-----\n";
const EMPTY_KEY = "-----BEGIN PRIVATE KEY-----\n-----END PRIVATE KEY-----\n";
const PUBLIC_KEY = "-----BEGIN PUBLIC KEY-----\naaaa1111bbbb2222\n-----END PUBLIC KEY-----\n";
const CERTIFICATE = '-----BEGIN CERTIFICATE-----\naaaa1111bbbb2222\n-----END CERTIFICATE-----\n';
const interpolatedPem = `-----BEGIN PRIVATE KEY-----\n${body}\n-----END PRIVATE KEY-----\n`;
const stripped = pem.replace("-----BEGIN PRIVATE KEY-----", "").replace("-----END PRIVATE KEY-----", "");

// The header form needs a credential of 16 characters or more with a letter and a digit, and no
// filler or word that says it is not real.
const SCHEME = "Bearer ";
const BASIC_SCHEME = "Basic ";
const placeholderHeader = "Bearer <token>";
const wrapperHeader = "Bearer {token}";
const variableHeader = "Bearer ${token}";
const interpolatedHeader = `Bearer ${token}`;
const shortCredential = "Bearer aaaaaaaaaaaaaa1";
const noDigit = "Bearer aaaabbbbccccdddd";
const noLetter = "Bearer 1111222233334444";
const dashes = "Bearer 0000-0000-0000-0000";
const sampleHeader = "Bearer sample-aaaa1111bbbb2222";
const yourHeader = "Bearer your-aaaa1111bbbb2222";
const spaced = "Bearer aaaa1111bbbb2222 and more";
const notAScheme = "Bearers aaaa1111bbbb2222";
const basicWord = "Basically aaaa1111bbbb2222";

// An `example` or `examples` key documents a sample header, as in an OpenAPI decorator.
@ApiHeader({ name: "Authorization", example: 'Bearer aaaa1111bbbb2222' })
class Documented {}
const documented = { name: "Authorization", examples: ["Bearer aaaa1111bbbb2222", "Basic dXNlcjpwYXNzMTIzNDU2Nzg="] };
const quotedKey = { "example": "Bearer aaaa1111bbbb2222" };
