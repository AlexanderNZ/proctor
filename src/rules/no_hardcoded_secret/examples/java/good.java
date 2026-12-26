// Code that C15 no-hardcoded-secret must not flag: the near misses of each filter, of the name test
// and of the places. The values that would be flagged are invented and of low entropy.
// This file is test data: it is not compiled.

public class Good {
    // Filter 1: no letter or digit.
    String n1Password = "";
    String n2Password = "   ";
    String n3Password = "****";
    String n4Password = "...";

    // Filter 2: a space, so a label, a message or a prompt.
    String n5Password = "Enter the password again";
    String n6Token = "Shown once per session";

    // Filter 3: a name, a key or a label, in any case and script.
    String n7Password = "password";
    String n8Password = "Password";
    String n9Password = "PASSWORD";
    String n10Password = "accessToken";
    String n11ApiKey = "ApiKey";
    String n12Password = "Passwort";
    String n13Password = "Contraseña";
    String n14Password = "パスワード";
    String n15Password = "Required";
    String n16Password = "Password:";
    String n17Password = "Password*";
    String n18Password = "N/A";
    String n19Password = "password.required";
    String n20SecretKey = "aws.s3.secret-key";
    String n21ClientSecret = "spring.security.oauth2.client.registration.google.client-secret";
    String n22AccessToken = "@accessToken";
    String n23Token = "@MyApp:token";
    String n24Token = "refresh_token:";
    String n25Password = "auth:password";
    String n26Token = "urn:ietf:params:oauth:token-type:access_token";

    // Filter 4: the name of an environment variable.
    String n27Password = "DB_PASSWORD";
    String n28SecretKey = "S3_SECRET_KEY";

    // Filter 5: a placeholder wrapper, or a variable reference with nothing in it but a name.
    String n29Password = "${db.password}";
    String n30Password = "${db.password:}";
    String n31Token = "{{token}}";
    String n32Password = "#{password}";
    String n33Password = "$(DbPassword)";
    String n34Password = "$DB_PASSWORD";
    String n35Token = "<token>";
    String n36Token = "{token}";
    String n37Password = "%PASSWORD%";

    // Filter 6: one filler.
    String n38Password = "xxxx";
    String n39Password = "XXXXXXXX";
    String n40Token = "00000000-0000-0000-0000-000000000000";

    // Filter 7: a value word that says the value is not real.
    String n41Password = "changeme";
    String n42ApiKey = "your-api-key-1";
    String n43ApiKey = "test_key_1";
    String n44ApiKey = "fakeKey99";
    String n45Password = "dummy";
    String n46Token = "sample-token-1";
    String n47Token = "placeholder";
    String n48Password = "example123";
    String n49Password = "mockPassword1";
    String n50Password = "stub-1";
    String n51Password = "redacted";

    // Filter 8: a URL with no @, or a path.
    String n52Token = "https://auth.example.org/oauth/token";
    String n53Token = "/oauth/token";
    String n54Token = "./auth/token-1";

    // A text block that holds a placeholder.
    String blockPassword = """
        Password
        """;

    // A name whose last word is not one of the words: the words before it say which noun it is.
    String passwordLabel = "aaaa1111bbbb2222";
    String passwordField = "aaaa1111bbbb2222";
    String passwordHint = "aaaa1111bbbb2222";
    static final String PASSWORD_MIN_LENGTH = "aaaa1111bbbb2222";
    String apiKeyHeader = "aaaa1111bbbb2222";
    String keyId = "aaaa1111bbbb2222";
    String TOKEN_KEY = "aaaa1111bbbb2222";
    String cacheKey = "aaaa1111bbbb2222";
    String tokenType = "aaaa1111bbbb2222";
    String tokenUrl = "aaaa1111bbbb2222";
    String secretName = "aaaa1111bbbb2222";
    String secretArn = "aaaa1111bbbb2222";
    String PASSWORD_ENV = "aaaa1111bbbb2222";
    String password2fa = "aaaa1111bbbb2222";
    String credentials = "aaaa1111bbbb2222";
    String key = "aaaa1111bbbb2222";
    String dbPass = "aaaa1111bbbb2222";
    String passWord = "aaaa1111bbbb2222";
    String DBPASSWORD = "aaaa1111bbbb2222";

    // A value that is not a literal.
    void notLiterals(String prefix, Config config) {
        String password = System.getenv("DB_PASSWORD");
        String apiKey = prefix + "aaaa1111bbbb2222";
        String token = "aaaa" + "1111bbbb2222";
        String secret = String.format("%s-aaaa1111", prefix);
        String clientSecret = config.get("aaaa1111bbbb2222");
        String accessToken = null;
        char[] pwd = prefix.toCharArray();
        String passphrase = settings.getOrDefault("aaaa1111bbbb2222", prefix);
    }

    // A place that is not a name given a value.
    void otherPlaces(Config config, Optional<String> found) {
        config.setUser("aaaa1111bbbb2222");
        config.setToken("aaaa1111bbbb2222", 3);
        config.getToken("aaaa1111bbbb2222");
        password += "aaaa1111bbbb2222";
        if (password.equals("aaaa1111bbbb2222")) {
            return;
        }
        var connection = getConnection(url, "sa", "aaaa1111bbbb2222");
        var builder = Credentials.builder().password("aaaa1111bbbb2222").build();
        var settings = Map.of("password", "aaaa1111bbbb2222");
        String name = found.orElse("aaaa1111bbbb2222");
        String user = settings.getOrDefault("db.user", "aaaa1111bbbb2222");
    }

    // An annotation element whose name does not say secret, and a value with no name.
    @Config(name = "aaaa1111bbbb2222")
    @Value("${db.password:aaaa1111bbbb2222}")
    String annotated;

    // The private key form needs the header, a line of key and the footer. A header alone is how
    // code that reads a key from the environment strips it. A public key and a certificate are
    // not private keys.
    static final String PEM_HEADER = "-----BEGIN RSA PRIVATE KEY-----";
    static final String PEM_HEADER_AND_BREAK = "-----BEGIN PRIVATE KEY-----\n";
    static final String PEM_FOOTER = "\n-----END PRIVATE KEY-----\n";
    static final String EMPTY_KEY = "-----BEGIN PRIVATE KEY-----\n-----END PRIVATE KEY-----\n";
    static final String PUBLIC_KEY = "-----BEGIN PUBLIC KEY-----\naaaa1111bbbb2222\n-----END PUBLIC KEY-----\n";
    static final String CERTIFICATE = "-----BEGIN CERTIFICATE-----\naaaa1111bbbb2222\n-----END CERTIFICATE-----\n";

    String strip(String pem) {
        return pem.replace("-----BEGIN PRIVATE KEY-----", "").replace("-----END PRIVATE KEY-----", "");
    }

    // The header form needs a credential of 16 characters or more with a letter and a digit, and no
    // filler or word that says it is not real.
    static final String SCHEME = "Bearer ";
    static final String BASIC_SCHEME = "Basic ";
    String placeholderHeader = "Bearer <token>";
    String wrapperHeader = "Bearer {token}";
    String variableHeader = "Bearer ${token}";
    String shortCredential = "Bearer aaaaaaaaaaaaaa1";
    String noDigit = "Bearer aaaabbbbccccdddd";
    String noLetter = "Bearer 1111222233334444";
    String dashes = "Bearer 0000-0000-0000-0000";
    String sampleHeader = "Bearer sample-aaaa1111bbbb2222";
    String yourHeader = "Bearer your-aaaa1111bbbb2222";
    String spaced = "Bearer aaaa1111bbbb2222 and more";
    String notAScheme = "Bearers aaaa1111bbbb2222";
    String basicWord = "Basically aaaa1111bbbb2222";

    // An `example` or `examples` of an annotation documents a sample header.
    @Parameter(name = "Authorization", example = "Bearer aaaa1111bbbb2222")
    void documented() {
    }

    @Parameter(name = "Authorization", examples = {"Bearer aaaa1111bbbb2222", "Basic dXNlcjpwYXNzMTIzNDU2Nzg="})
    void documentedMany() {
    }
}
