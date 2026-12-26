// Code that C15 no-hardcoded-secret must flag. Each flagged line ends with the expect marker. The
// finding starts at the string literal, so the marker is on the line where the literal starts. The
// values are invented, of low entropy, and in no format of a provider.
// This file is test data: it is not compiled.

@DataSourceDefinition(name = "orders", password = "aaaa1111bbbb2222") // proctor: expect
public class Bad {
    // A field, a constant and a local.
    private static final String DB_PASSWORD = "hunter2"; // proctor: expect
    private String apiKey = "0a0a0a0a1b1b1b1b"; // proctor: expect
    static final String ADMIN_PASSWD = "aB3dE5fG"; // proctor: expect
    String adminPwd = "aaaa1111bbbb2222"; // proctor: expect
    String keyPassphrase = "aaaa1111bbbb2222"; // proctor: expect
    String clientSecret = "aaaa1111bbbb2222"; // proctor: expect
    String accessToken = "aaaa1111bbbb2222"; // proctor: expect
    String APIKEY = "aaaa1111bbbb2222"; // proctor: expect
    String accessKey = "aaaa1111bbbb2222"; // proctor: expect
    String privateKey = "aaaa1111bbbb2222"; // proctor: expect
    String stripe_secret_key = "aaaa1111bbbb2222"; // proctor: expect
    String signing_key = "aaaa1111bbbb2222"; // proctor: expect
    String encryption_key = "aaaa1111bbbb2222"; // proctor: expect
    String signing_key_2 = null, API_KEY = "aaaa1111bbbb2222"; // proctor: expect
    String hexSecret = "9f86d081884c7d659a2feaa0c55ad015"; // proctor: expect

    void declarations() {
        String secret = "aaaa1111bbbb2222"; // proctor: expect
        final var token = "aaaa1111bbbb2222"; // proctor: expect
    }

    // An assignment, also to a field of this or of another object.
    void assignments(Config config) {
        password = "aaaa1111bbbb2222"; // proctor: expect
        this.password = "aaaa1111bbbb2222"; // proctor: expect
        config.db.password = "aaaa1111bbbb2222"; // proctor: expect
        config.setApiKey("aaaa1111bbbb2222"); // proctor: expect
        setToken("aaaa1111bbbb2222"); // proctor: expect
    }

    // The value is wrapped once in the call that turns it into the type of the name.
    void wrapped() {
        char[] password = "aaaa1111bbbb2222".toCharArray(); // proctor: expect
        byte[] secret = "aaaa1111bbbb2222".getBytes(StandardCharsets.UTF_8); // proctor: expect
        byte[] token = "aaaa1111bbbb2222".getBytes(); // proctor: expect
    }

    // A fallback is a value too.
    void fallbacks(Map<String, String> settings, Optional<String> found) {
        String dbPassword = settings.getOrDefault("db.password", "aaaa1111bbbb2222"); // proctor: expect
        String apiKey = found.orElse("aaaa1111bbbb2222"); // proctor: expect
        String clientSecret = environment.getOrDefault("CLIENT_SECRET", "aaaa1111bbbb2222"); // proctor: expect
    }

    // A Spring placeholder with a default is a fallback too: only an empty default is a name.
    String springPassword = "${db.password:aaaa1111bbbb2222}"; // proctor: expect

    // An annotation element.
    @Config(token = "aaaa1111bbbb2222") // proctor: expect
    void annotated() {
    }

    // A value with a digit inside a word is not a name, a key or a label.
    String camelPassword = "aB3dE5fG"; // proctor: expect
    String dashedToken = "abc-1"; // proctor: expect
    String upperSecret = "ABCDEF123456"; // proctor: expect
    String shortToken = "hunter2"; // proctor: expect

    // The private key form: a whole PEM private key, under any name or none. A line break is an
    // escaped one here, as in the one-line key of a service-account file.
    String pem = "-----BEGIN PRIVATE KEY-----\naaaa1111bbbb2222\n-----END PRIVATE KEY-----\n"; // proctor: expect
    String rsa = "-----BEGIN RSA PRIVATE KEY-----\r\naaaa1111bbbb2222\r\n-----END RSA PRIVATE KEY-----"; // proctor: expect
    String ec = "-----BEGIN EC PRIVATE KEY-----\naaaa1111bbbb2222\n-----END EC PRIVATE KEY-----\n"; // proctor: expect
    String ssh = "-----BEGIN OPENSSH PRIVATE KEY-----\naaaa1111bbbb2222\n-----END OPENSSH PRIVATE KEY-----\n"; // proctor: expect
    String lines = "-----BEGIN PRIVATE KEY-----\naaaa1111bbbb2222\nbbbb2222cccc3333\n-----END PRIVATE KEY-----"; // proctor: expect
    String privateKey = "-----BEGIN PRIVATE KEY-----\naaaa1111bbbb2222\n-----END PRIVATE KEY-----\n"; // proctor: expect

    void upload(Client client) {
        client.upload("-----BEGIN PRIVATE KEY-----\naaaa1111bbbb2222\n-----END PRIVATE KEY-----\n"); // proctor: expect
    }

    // The header form: `Bearer` or `Basic`, in any case, and a credential of 16 characters or more
    // with a letter and a digit, under any name or none.
    String authorization = "Bearer aaaa1111bbbb2222"; // proctor: expect
    String lowerCase = "bearer aaaa1111bbbb2222"; // proctor: expect
    String upperCase = "BEARER aaaa1111bbbb2222"; // proctor: expect
    String basic = "Basic dXNlcjpwYXNzMTIzNDU2Nzg="; // proctor: expect
    String dotted = "Bearer aaaa1111.bbbb2222-cccc3333~dddd+eeee/ffff="; // proctor: expect
    String exactly16 = "Bearer aaaaaaaaaaaaaaa1"; // proctor: expect

    void send(Request request) {
        request.header("Authorization", "Bearer aaaa1111bbbb2222"); // proctor: expect
    }

    // An `example` of another name than the one of the annotation element is not the exempt one.
    @Parameter(name = "Authorization", description = "Bearer aaaa1111bbbb2222") // proctor: expect
    void documented() {
    }
}
