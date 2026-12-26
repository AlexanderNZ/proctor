// Code that C15 no-hardcoded-secret must flag. Each flagged line ends with the expect marker. The
// finding starts at the string literal, so the marker is on the line where the literal starts. The
// values are invented, of low entropy, and in no format of a provider.
// This file is test data: it is not compiled.

// A const, a let and a var.
const dbPassword = "hunter2"; // proctor: expect
const apiKey = '0a0a0a0a1b1b1b1b'; // proctor: expect
let ADMIN_PASSWD = "aB3dE5fG"; // proctor: expect
var adminPwd = "aaaa1111bbbb2222"; // proctor: expect
const keyPassphrase = "aaaa1111bbbb2222"; // proctor: expect
const clientSecret = "aaaa1111bbbb2222"; // proctor: expect
const accessToken: string = "aaaa1111bbbb2222"; // proctor: expect
const APIKEY = "aaaa1111bbbb2222"; // proctor: expect
const accessKey = "aaaa1111bbbb2222"; // proctor: expect
const privateKey = "aaaa1111bbbb2222"; // proctor: expect
const stripeSecretKey = "aaaa1111bbbb2222"; // proctor: expect
const signing_key = "aaaa1111bbbb2222"; // proctor: expect
const encryptionKey = "aaaa1111bbbb2222"; // proctor: expect
const hexSecret = "9f86d081884c7d659a2feaa0c55ad015"; // proctor: expect
const templateToken = `aaaa1111bbbb2222`; // proctor: expect

class Client {
    // A class field.
    secret = "aaaa1111bbbb2222"; // proctor: expect
    static readonly pwd = 'aaaa1111bbbb2222'; // proctor: expect
    private apiKey: string = "aaaa1111bbbb2222"; // proctor: expect

    // A parameter default, and a default in a destructuring pattern.
    constructor(public password = "aaaa1111bbbb2222") {} // proctor: expect

    connect(token = "aaaa1111bbbb2222") {} // proctor: expect

    reconnect({ secret = "aaaa1111bbbb2222" } = {}) {} // proctor: expect

    // An assignment, also to a member.
    configure(config: Config) {
        this.password = "aaaa1111bbbb2222"; // proctor: expect
        config.db.password = "aaaa1111bbbb2222"; // proctor: expect
        password = "aaaa1111bbbb2222"; // proctor: expect
        this.token ||= "aaaa1111bbbb2222"; // proctor: expect
        secret ??= "aaaa1111bbbb2222"; // proctor: expect

        // A setter with one argument.
        config.setApiKey("aaaa1111bbbb2222"); // proctor: expect
        setToken("aaaa1111bbbb2222"); // proctor: expect
    }
}

// An object literal key, a name or a string.
const options = {
    apiKey: "aaaa1111bbbb2222", // proctor: expect
    "api-key": "aaaa1111bbbb2222", // proctor: expect
    'client_secret': 'aaaa1111bbbb2222', // proctor: expect
    password,
    nested: { token: "aaaa1111bbbb2222" }, // proctor: expect
};

// A fallback is a value too.
const environmentApiKey = process.env.API_KEY || "aaaa1111bbbb2222"; // proctor: expect
const fallbackApiKey = process.env.API_KEY || "aaaa1111bbbb2222"; // proctor: expect
const fallbackToken = process.env.TOKEN ?? "aaaa1111bbbb2222"; // proctor: expect
const fallbackPassword = first || second || "aaaa1111bbbb2222"; // proctor: expect
const fallbackSecret = config.get("secret") ?? `aaaa1111bbbb2222`; // proctor: expect

// A value with a digit inside a word is not a name, a key or a label.
const camelPassword = "aB3dE5fG"; // proctor: expect
const dashedToken = "abc-1"; // proctor: expect
const upperSecret = "ABCDEF123456"; // proctor: expect
const shortToken = "hunter2"; // proctor: expect

// The private key form: a whole PEM private key, under any name or none. A line break is an
// escaped one here, as in the one-line key of a service-account file.
const pem = "-----BEGIN PRIVATE KEY-----\naaaa1111bbbb2222\n-----END PRIVATE KEY-----\n"; // proctor: expect
const rsa = '-----BEGIN RSA PRIVATE KEY-----\r\naaaa1111bbbb2222\r\n-----END RSA PRIVATE KEY-----'; // proctor: expect
const ec = `-----BEGIN EC PRIVATE KEY-----\naaaa1111bbbb2222\n-----END EC PRIVATE KEY-----\n`; // proctor: expect
const ssh = "-----BEGIN OPENSSH PRIVATE KEY-----\naaaa1111bbbb2222\n-----END OPENSSH PRIVATE KEY-----\n"; // proctor: expect
const lines = "-----BEGIN PRIVATE KEY-----\naaaa1111bbbb2222\nbbbb2222cccc3333\n-----END PRIVATE KEY-----"; // proctor: expect
const privateKeyPem = "-----BEGIN PRIVATE KEY-----\naaaa1111bbbb2222\n-----END PRIVATE KEY-----\n"; // proctor: expect
upload("-----BEGIN PRIVATE KEY-----\naaaa1111bbbb2222\n-----END PRIVATE KEY-----\n"); // proctor: expect
const credentials = { private_key: "-----BEGIN PRIVATE KEY-----\naaaa1111bbbb2222\n-----END PRIVATE KEY-----\n" }; // proctor: expect

// The header form: `Bearer` or `Basic`, in any case, and a credential of 16 characters or more
// with a letter and a digit, under any name or none.
const authorization = "Bearer aaaa1111bbbb2222"; // proctor: expect
const lowerCase = 'bearer aaaa1111bbbb2222'; // proctor: expect
const upperCase = `BEARER aaaa1111bbbb2222`; // proctor: expect
const basic = "Basic dXNlcjpwYXNzMTIzNDU2Nzg="; // proctor: expect
const dotted = "Bearer aaaa1111.bbbb2222-cccc3333~dddd+eeee/ffff="; // proctor: expect
const exactly16 = "Bearer aaaaaaaaaaaaaaa1"; // proctor: expect
fetch(url, { headers: { Authorization: "Bearer aaaa1111bbbb2222" } }); // proctor: expect
request.setHeader("Authorization", 'Bearer aaaa1111bbbb2222'); // proctor: expect

// Another key than `example` and `examples` is not exempt.
const described = { name: "Authorization", description: "Bearer aaaa1111bbbb2222" }; // proctor: expect
