// Code that R7b no-call-without-timeout must catch: a java.net.http request
// with no time limit. Each line that it must flag ends with the expect marker.
// This file is test data: it is not compiled.

import java.net.URI;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
import java.time.Duration;

class Bad {
    HttpRequest aRequestWithNoTimeout(URI uri) {
        return HttpRequest.newBuilder(uri).build(); // proctor: expect
    }

    HttpRequest aChainOverManyLines(URI uri) {
        return HttpRequest.newBuilder() // proctor: expect
            .uri(uri)
            .header("Accept", "application/json")
            .GET()
            .build();
    }

    // `connectTimeout` on the client limits only the time to open a
    // connection, not the wait for a reply.
    String aClientWithOnlyAConnectTimeout(URI uri) throws Exception {
        HttpClient client = HttpClient.newBuilder()
            .connectTimeout(Duration.ofSeconds(5))
            .build();
        return client.send(
            HttpRequest.newBuilder(uri).build(), // proctor: expect
            HttpResponse.BodyHandlers.ofString()
        ).body();
    }

    // The request is built in an argument of a call that has a timeout. That
    // timeout is not part of the chain that builds the request.
    Call aTimeoutOnAnotherCall(Calls calls, URI uri) {
        return calls.of(HttpRequest.newBuilder(uri).build()) // proctor: expect
            .timeout(Duration.ofSeconds(5));
    }

    // The class written with its package name.
    HttpRequest withThePackageName(URI uri) {
        return java.net.http.HttpRequest.newBuilder(uri).build(); // proctor: expect
    }
}
