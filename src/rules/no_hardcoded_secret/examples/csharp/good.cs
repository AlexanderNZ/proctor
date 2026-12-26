// Code that C15 no-hardcoded-secret must not flag: the near misses of each filter, of the name test
// and of the places. The values that would be flagged are invented and of low entropy.
// This file is test data: it is not compiled.

public class Good
{
    // Filter 1: no letter or digit.
    string n1Password = "";
    string n2Password = "   ";
    string n3Password = "****";
    string n4Password = "...";

    // Filter 2: a space, so a label, a message or a prompt.
    string n5Password = "Enter the password again";
    string n6Token = "Shown once per session";

    // Filter 3: a name, a key or a label, in any case and script.
    string n7Password = "password";
    string n8Password = "Password";
    string n9Password = "PASSWORD";
    string n10Password = "accessToken";
    string n11ApiKey = "ApiKey";
    string n12Password = "Passwort";
    string n13Password = "Contraseña";
    string n14Password = "パスワード";
    string n15Password = "Required";
    string n16Password = "Password:";
    string n17Password = "Password*";
    string n18Password = "N/A";
    string n19Password = "password.required";
    string n20SecretKey = "aws.s3.secret-key";
    string n21ClientSecret = "Authentication:Google:ClientSecret";
    string n22SecretKey = "Jwt:SecretKey";
    string n23AccessToken = "@accessToken";
    string n24Token = "@MyApp:token";
    string n25Token = "refresh_token:";
    string n26Password = "auth:password";
    string n27Token = "urn:ietf:params:oauth:token-type:access_token";

    // Filter 4: the name of an environment variable.
    string n28Password = "DB_PASSWORD";
    string n29SecretKey = "S3_SECRET_KEY";

    // Filter 5: a placeholder wrapper, or a variable reference with nothing in it but a name.
    string n30Password = "${db.password}";
    string n31Password = "${db.password:}";
    string n32Token = "{{token}}";
    string n33Password = "#{password}";
    string n34Password = "$(DbPassword)";
    string n35Password = "$DB_PASSWORD";
    string n36Token = "<token>";
    string n37Token = "{token}";
    string n38Password = "%PASSWORD%";

    // Filter 6: one filler.
    string n39Password = "xxxx";
    string n40Password = "XXXXXXXX";
    string n41Token = "00000000-0000-0000-0000-000000000000";

    // Filter 7: a value word that says the value is not real.
    string n42Password = "changeme";
    string n43ApiKey = "your-api-key-1";
    string n44ApiKey = "test_key_1";
    string n45ApiKey = "fakeKey99";
    string n46Password = "dummy";
    string n47Token = "sample-token-1";
    string n48Token = "placeholder";
    string n49Password = "example123";
    string n50Password = "mockPassword1";
    string n51Password = "stub-1";
    string n52Password = "redacted";

    // Filter 8: a URL with no @, or a path.
    string n53Token = "https://auth.example.org/oauth/token";
    string n54Token = "/oauth/token";
    string n55Token = "./auth/token-1";

    // A verbatim string and a raw string that hold a placeholder.
    string verbatimPassword = @"Password";
    string rawPassword = """Password""";
    string rawBlockPassword = """
        Password
        """;

    // A name whose last word is not one of the words: the words before it say which noun it is.
    string passwordLabel = "aaaa1111bbbb2222";
    string passwordField = "aaaa1111bbbb2222";
    string passwordHint = "aaaa1111bbbb2222";
    const string PasswordMinLength = "aaaa1111bbbb2222";
    string apiKeyHeader = "aaaa1111bbbb2222";
    string keyId = "aaaa1111bbbb2222";
    string TOKEN_KEY = "aaaa1111bbbb2222";
    string cacheKey = "aaaa1111bbbb2222";
    string tokenType = "aaaa1111bbbb2222";
    string tokenUrl = "aaaa1111bbbb2222";
    string secretName = "aaaa1111bbbb2222";
    string secretArn = "aaaa1111bbbb2222";
    string PASSWORD_ENV = "aaaa1111bbbb2222";
    string credentials = "aaaa1111bbbb2222";
    string key = "aaaa1111bbbb2222";
    string dbPass = "aaaa1111bbbb2222";
    string passWord = "aaaa1111bbbb2222";
    string DBPASSWORD = "aaaa1111bbbb2222";
    public string TokenKey { get; set; } = "aaaa1111bbbb2222";

    // A value that is not a literal.
    void NotLiterals(string prefix, IConfiguration config)
    {
        string password = Environment.GetEnvironmentVariable("DB_PASSWORD");
        string apiKey = prefix + "aaaa1111bbbb2222";
        string token = "aaaa" + "1111bbbb2222";
        string secret = $"{prefix}-aaaa1111";
        string interpolatedToken = $@"{prefix}aaaa1111";
        var clientSecret = config["ClientSecret"];
        var accessToken = config["AccessToken"] ?? "";
        var passphrase = settings.GetValueOrDefault("aaaa1111bbbb2222", prefix);
        string empty = default;
    }

    // A place that is not a name given a value.
    void OtherPlaces(Client client, Dictionary<string, string> settings)
    {
        client.SetUser("aaaa1111bbbb2222");
        client.SetToken("aaaa1111bbbb2222", 3);
        client.GetToken("aaaa1111bbbb2222");
        password += "aaaa1111bbbb2222";
        if (password == "aaaa1111bbbb2222")
        {
            return;
        }
        var connection = GetConnection(url, "sa", "aaaa1111bbbb2222");
        var user = settings.GetValueOrDefault("db.user", "aaaa1111bbbb2222");
        var other = new Options { UserName = "aaaa1111bbbb2222" };
        Connect(url, user: "aaaa1111bbbb2222");
        var name = config["Name"] ?? "aaaa1111bbbb2222";
    }

    // An attribute argument whose name does not say secret, and a parameter default likewise.
    [Database(Name = "aaaa1111bbbb2222")]
    void Annotated(string name = "aaaa1111bbbb2222") { }

    // The private key form needs the header, a line of key and the footer. A header alone is how
    // code that reads a key from the environment strips it. A public key and a certificate are
    // not private keys.
    const string PemHeader = "-----BEGIN RSA PRIVATE KEY-----";
    const string PemHeaderAndBreak = "-----BEGIN PRIVATE KEY-----\n";
    const string PemFooter = "\n-----END PRIVATE KEY-----\n";
    const string EmptyKey = "-----BEGIN PRIVATE KEY-----\n-----END PRIVATE KEY-----\n";
    const string PublicKey = "-----BEGIN PUBLIC KEY-----\naaaa1111bbbb2222\n-----END PUBLIC KEY-----\n";
    const string Certificate = "-----BEGIN CERTIFICATE-----\naaaa1111bbbb2222\n-----END CERTIFICATE-----\n";

    string Strip(string pem) => pem.Replace("-----BEGIN PRIVATE KEY-----", "").Replace("-----END PRIVATE KEY-----", "");

    // The header form needs a credential of 16 characters or more with a letter and a digit, and no
    // filler or word that says it is not real.
    const string Scheme = "Bearer ";
    const string BasicScheme = "Basic ";
    string placeholderHeader = "Bearer <token>";
    string wrapperHeader = "Bearer {token}";
    string variableHeader = "Bearer ${token}";
    string interpolatedHeader = $"Bearer {token}";
    string shortCredential = "Bearer aaaaaaaaaaaaaa1";
    string noDigit = "Bearer aaaabbbbccccdddd";
    string noLetter = "Bearer 1111222233334444";
    string dashes = "Bearer 0000-0000-0000-0000";
    string sampleHeader = "Bearer sample-aaaa1111bbbb2222";
    string yourHeader = "Bearer your-aaaa1111bbbb2222";
    string spaced = "Bearer aaaa1111bbbb2222 and more";
    string notAScheme = "Bearers aaaa1111bbbb2222";
    string basicWord = "Basically aaaa1111bbbb2222";

    // An `Example` or `Examples` of an attribute, and a named argument `example`, document a sample
    // header.
    [Parameter(Name = "Authorization", Example = "Bearer aaaa1111bbbb2222")]
    void Documented()
    {
        Describe(example: "Bearer aaaa1111bbbb2222");
        Describe(examples: "Basic dXNlcjpwYXNzMTIzNDU2Nzg=");
    }
}
