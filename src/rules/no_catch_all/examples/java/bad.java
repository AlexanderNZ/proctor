// Code that C1 no-catch-all must catch. Each line that it must flag ends with
// the expect marker. This file is test data: it is not compiled.

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;

class Bad {
    String catchesException(Path path) {
        try {
            return Files.readString(path);
        } catch (Exception e) { // proctor: expect
            return "";
        }
    }

    String catchesThrowable(Path path) {
        try {
            return Files.readString(path);
        } catch (Throwable t) { // proctor: expect
            return "";
        }
    }

    String catchesExceptionWithAModifier(Path path) {
        try {
            return Files.readString(path);
        } catch (final Exception e) { // proctor: expect
            return "";
        }
    }

    String multiCatchWithExceptionFirst(Path path) {
        try {
            return Files.readString(path);
        } catch (Exception | Error e) { // proctor: expect
            return "";
        }
    }

    String multiCatchWithExceptionLast(Path path) {
        try {
            return Files.readString(path);
        } catch (Error | Exception e) { // proctor: expect
            return "";
        }
    }

    String catchesExceptionWithItsPackage(Path path) {
        try {
            return Files.readString(path);
        } catch (java.lang.Exception e) { // proctor: expect
            return "";
        }
    }

    String catchesThrowableWithItsPackage(Path path) {
        try {
            return Files.readString(path);
        } catch (java.lang.Throwable t) { // proctor: expect
            return "";
        }
    }

    String catchAllThatLogsAndReturnsAFallback(Path path) {
        try {
            return Files.readString(path);
        } catch (Exception e) { // proctor: expect
            LOGGER.warn("cannot read " + path, e);
            return "";
        }
    }

    String catchAllThatDoesNothing(Path path) {
        try {
            return Files.readString(path);
        } catch (Exception e) {} // proctor: expect
        return "";
    }

    String catchAllInsideACatchThatRethrows(Path path) {
        try {
            return Files.readString(path);
        } catch (IOException e) {
            try {
                cleanUp(path);
            } catch (Exception inner) { // proctor: expect
                LOGGER.warn("cleanup failed", inner);
            }
            throw new IllegalStateException(e);
        }
    }

    void catchAllWithSeveralCatches(Path path) {
        try {
            Files.delete(path);
        } catch (IOException e) {
            LOGGER.warn("cannot delete " + path, e);
        } catch (Exception e) { // proctor: expect
            LOGGER.error("unexpected", e);
        }
    }
}
