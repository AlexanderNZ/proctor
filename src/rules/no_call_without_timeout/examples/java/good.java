// Code that R7b no-call-without-timeout must leave alone. This file is test
// data: it is not compiled.

import java.net.URI;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.time.Duration;

class Good {
    HttpRequest aRequestWithATimeout(URI uri) {
        return HttpRequest.newBuilder(uri).timeout(Duration.ofSeconds(10)).build();
    }

    HttpRequest aChainWithATimeoutOverManyLines(URI uri) {
        return HttpRequest.newBuilder()
            .uri(uri)
            .timeout(Duration.ofSeconds(10))
            .GET()
            .build();
    }

    // The client has no reply timeout of its own: each request sets one.
    HttpClient aClient() {
        return HttpClient.newHttpClient();
    }

    HttpClient aClientFromABuilder() {
        return HttpClient.newBuilder().connectTimeout(Duration.ofSeconds(5)).build();
    }

    // A builder kept in a variable: its chain does not reach `.build()`, so
    // the rule cannot see whether a later statement sets a timeout.
    HttpRequest.Builder aBuilderInAVariable(URI uri) {
        HttpRequest.Builder builder = HttpRequest.newBuilder(uri);
        return builder;
    }

    // Another type with the same method names.
    Request anotherBuilder(URI uri) {
        return Request.newBuilder(uri).build();
    }

    // A class of another package with the same name.
    Object anotherClassWithTheSameName(URI uri) {
        return com.example.http.HttpRequest.newBuilder(uri).build();
    }
}
