// Code that C15 no-hardcoded-secret must flag. Each flagged line ends with the expect marker. The
// finding starts at the string literal, so the marker is on the line where the literal starts. The
// values are invented, of low entropy, and in no format of a provider.
// This file is test data: it is not compiled.

[Database(Name = "orders", Password = "aaaa1111bbbb2222")] // proctor: expect
public class Bad
{
    // A field, a constant and a local.
    private const string DbPassword = "hunter2"; // proctor: expect
    private string apiKey = "0a0a0a0a1b1b1b1b"; // proctor: expect
    static readonly string AdminPasswd = "aB3dE5fG"; // proctor: expect
    string adminPwd = "aaaa1111bbbb2222"; // proctor: expect
    string keyPassphrase = "aaaa1111bbbb2222"; // proctor: expect
    string clientSecret = "aaaa1111bbbb2222"; // proctor: expect
    string accessToken = "aaaa1111bbbb2222"; // proctor: expect
    string APIKEY = "aaaa1111bbbb2222"; // proctor: expect
    string accessKey = "aaaa1111bbbb2222"; // proctor: expect
    string privateKey = "aaaa1111bbbb2222"; // proctor: expect
    string stripeSecretKey = "aaaa1111bbbb2222"; // proctor: expect
    string signing_key = "aaaa1111bbbb2222"; // proctor: expect
    string encryptionKey = "aaaa1111bbbb2222"; // proctor: expect
    string hexSecret = "9f86d081884c7d659a2feaa0c55ad015"; // proctor: expect

    // A property initialiser.
    public string ApiKey { get; set; } = "aaaa1111bbbb2222"; // proctor: expect
    public string Token { get; } = "aaaa1111bbbb2222"; // proctor: expect

    void Declarations()
    {
        string secret = "aaaa1111bbbb2222"; // proctor: expect
        var token = "aaaa1111bbbb2222"; // proctor: expect
    }

    // An assignment, also to a member, and inside an object initialiser.
    void Assignments(Config config)
    {
        password = "aaaa1111bbbb2222"; // proctor: expect
        this.Password = "aaaa1111bbbb2222"; // proctor: expect
        config.Db.Password = "aaaa1111bbbb2222"; // proctor: expect
        var options = new Options { ApiKey = "aaaa1111bbbb2222" }; // proctor: expect
        token ??= "aaaa1111bbbb2222"; // proctor: expect
    }

    // A named argument, a setter with one argument and a parameter default.
    void Calls(Client client, string password = "aaaa1111bbbb2222") // proctor: expect
    {
        Connect(url, password: "aaaa1111bbbb2222"); // proctor: expect
        client.SetToken("aaaa1111bbbb2222"); // proctor: expect
        SetApiKey("aaaa1111bbbb2222"); // proctor: expect
    }

    // The value is wrapped once in the call that turns it into the type of the name.
    void Wrapped()
    {
        char[] password = "aaaa1111bbbb2222".ToCharArray(); // proctor: expect
    }

    // A verbatim string and a raw string.
    void Strings()
    {
        string password = @"aaaa1111bbbb2222"; // proctor: expect
        string secret = """aaaa1111bbbb2222"""; // proctor: expect
    }

    // A fallback is a value too.
    void Fallbacks(IConfiguration config, Dictionary<string, string> settings)
    {
        var apiKey = config["ApiKey"] ?? "aaaa1111bbbb2222"; // proctor: expect
        var dbPassword = settings.GetValueOrDefault("db.password", "aaaa1111bbbb2222"); // proctor: expect
        var clientSecret = config["Secret"] ?? other ?? "aaaa1111bbbb2222"; // proctor: expect
    }

    // A local function's parameter default.
    void Local()
    {
        void Inner(string pwd = "aaaa1111bbbb2222") { } // proctor: expect
    }

    // A value with a digit inside a word is not a name, a key or a label.
    string camelPassword = "aB3dE5fG"; // proctor: expect
    string dashedToken = "abc-1"; // proctor: expect
    string upperSecret = "ABCDEF123456"; // proctor: expect
    string shortToken = "hunter2"; // proctor: expect

    // The private key form: a whole PEM private key, under any name or none. A line break is an
    // escaped one here, as in the one-line key of a service-account file.
    string pem = "-----BEGIN PRIVATE KEY-----\naaaa1111bbbb2222\n-----END PRIVATE KEY-----\n"; // proctor: expect
    string rsa = "-----BEGIN RSA PRIVATE KEY-----\r\naaaa1111bbbb2222\r\n-----END RSA PRIVATE KEY-----"; // proctor: expect
    string ec = "-----BEGIN EC PRIVATE KEY-----\naaaa1111bbbb2222\n-----END EC PRIVATE KEY-----\n"; // proctor: expect
    string ssh = "-----BEGIN OPENSSH PRIVATE KEY-----\naaaa1111bbbb2222\n-----END OPENSSH PRIVATE KEY-----\n"; // proctor: expect
    string lines = "-----BEGIN PRIVATE KEY-----\naaaa1111bbbb2222\nbbbb2222cccc3333\n-----END PRIVATE KEY-----"; // proctor: expect
    string verbatim = @"-----BEGIN PRIVATE KEY-----\naaaa1111bbbb2222\n-----END PRIVATE KEY-----\n"; // proctor: expect
    string raw = """-----BEGIN PRIVATE KEY-----\naaaa1111bbbb2222\n-----END PRIVATE KEY-----\n"""; // proctor: expect
    string privateKeyPem = "-----BEGIN PRIVATE KEY-----\naaaa1111bbbb2222\n-----END PRIVATE KEY-----\n"; // proctor: expect

    void Upload(Client client)
    {
        client.Upload("-----BEGIN PRIVATE KEY-----\naaaa1111bbbb2222\n-----END PRIVATE KEY-----\n"); // proctor: expect
    }

    // The header form: `Bearer` or `Basic`, in any case, and a credential of 16 characters or more
    // with a letter and a digit, under any name or none.
    string authorization = "Bearer aaaa1111bbbb2222"; // proctor: expect
    string lowerCase = "bearer aaaa1111bbbb2222"; // proctor: expect
    string upperCase = "BEARER aaaa1111bbbb2222"; // proctor: expect
    string basic = "Basic dXNlcjpwYXNzMTIzNDU2Nzg="; // proctor: expect
    string dotted = "Bearer aaaa1111.bbbb2222-cccc3333~dddd+eeee/ffff="; // proctor: expect
    string exactly16 = "Bearer aaaaaaaaaaaaaaa1"; // proctor: expect
    string verbatimHeader = @"Bearer aaaa1111bbbb2222"; // proctor: expect

    void Send(Request request)
    {
        request.AddHeader("Authorization", "Bearer aaaa1111bbbb2222"); // proctor: expect
    }

    // A named argument and an attribute argument of another name than `example` are not exempt.
    [Parameter(Name = "Authorization", Description = "Bearer aaaa1111bbbb2222")] // proctor: expect
    void Documented()
    {
        Describe(text: "Bearer aaaa1111bbbb2222"); // proctor: expect
    }
}
