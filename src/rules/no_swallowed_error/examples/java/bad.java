// Code that R1 no-swallowed-error must catch. Each line that it must flag ends
// with the expect marker. This file is test data: it is not compiled.

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;

class Bad {
    void emptyCatch(Path path) {
        try {
            Files.delete(path);
        } catch (IOException e) {} // proctor: expect
    }

    void emptyCatchOverTwoLines(Path path) {
        try {
            Files.delete(path);
        } catch (IOException e) { // proctor: expect
        }
    }

    void catchWithOnlyAComment(Path path) {
        try {
            Files.delete(path);
        } catch (IOException e) { // proctor: expect
            // The file is optional.
        }
    }

    void catchWithOnlyATodo(Path path) {
        try {
            Files.delete(path);
        } catch (IOException e) { // proctor: expect
            // TODO handle this
        }
    }

    void catchWithOnlyAFixmeBlockComment(Path path) {
        try {
            Files.delete(path);
        } catch (IOException e) { // proctor: expect
            /* FIXME: the caller should hear about this */
        }
    }

    void catchThatOnlyPrints(Path path) {
        try {
            Files.delete(path);
        } catch (IOException e) { // proctor: expect
            System.out.println("cannot delete " + path);
        }
    }

    void catchThatOnlyPrintsToStderr(Path path) {
        try {
            Files.delete(path);
        } catch (IOException e) { // proctor: expect
            System.err.println("cannot delete " + path + ": " + e);
        }
    }

    void catchThatOnlyPrintsTheStackTrace(Path path) {
        try {
            Files.delete(path);
        } catch (IOException e) { // proctor: expect
            e.printStackTrace();
        }
    }

    void catchThatOnlyLogs(Path path) {
        try {
            Files.delete(path);
        } catch (IOException e) { // proctor: expect
            log.warn("cannot delete {}", path, e);
        }
    }

    void catchThatOnlyLogsTwiceWithAComment(Path path) {
        try {
            Files.delete(path);
        } catch (IOException e) { // proctor: expect
            // Retrying is someone else's job.
            LOGGER.error("cannot delete " + path, e);
            Bad.logger.debug("the file stays");
        }
    }

    String broadCatchThatReturnsAFallback(Path path) {
        try {
            return Files.readString(path);
        } catch (Exception e) { // proctor: expect
            return "";
        }
    }

    void broadCatchOfThrowable(Runnable job) {
        try {
            job.run();
        } catch (Throwable t) { // proctor: expect
            failed = true;
        }
    }

    void broadCatchInAMultiCatch(Path path) {
        try {
            Files.delete(path);
        } catch (IOException | Exception e) { // proctor: expect
            failed = true;
        }
    }

    void broadCatchWithTheFullName(Path path) {
        try {
            Files.delete(path);
        } catch (java.lang.Exception e) { // proctor: expect
            failed = true;
        }
    }

    void broadCatchThatLogsAndCarriesOn(Path path) {
        try {
            Files.delete(path);
        } catch (Exception e) { // proctor: expect
            log.error("cannot delete", e);
            failed = true;
        }
    }

    void broadCatchAfterANarrowOneThatRethrows(Path path) {
        try {
            Files.delete(path);
        } catch (IOException e) {
            throw new IllegalStateException(e);
        } catch (Exception e) { // proctor: expect
            failed = true;
        }
    }

    void broadCatchInTryWithResources(Path path) throws IOException {
        try (var in = Files.newInputStream(path)) {
            in.read();
        } catch (Exception e) { // proctor: expect
            failed = true;
        }
    }

    void swallowedCatchInsideAHandlerThatRethrows(Path path) {
        try {
            Files.delete(path);
        } catch (IOException e) {
            try {
                Files.delete(backup(path));
            } catch (IOException again) {} // proctor: expect
            throw new IllegalStateException(e);
        }
    }
}
