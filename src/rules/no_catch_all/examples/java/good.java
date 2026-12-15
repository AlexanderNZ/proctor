// Code that C1 no-catch-all must leave alone. This file is test data: it is
// not compiled.

import java.io.IOException;
import java.io.UncheckedIOException;
import java.nio.file.Files;
import java.nio.file.Path;

class Good {
    String catchesANarrowerType(Path path) {
        try {
            return Files.readString(path);
        } catch (IOException e) {
            return "";
        }
    }

    String catchesSeveralNarrowTypes(Path path) {
        try {
            return Files.readString(path);
        } catch (IOException | IllegalStateException e) {
            return "";
        }
    }

    String catchesRuntimeException(Path path) {
        try {
            return Files.readString(path);
        } catch (RuntimeException e) {
            return "";
        }
    }

    String catchesATypeWhoseNameEndsInException(Path path) {
        try {
            return Files.readString(path);
        } catch (UncheckedIOException e) {
            return "";
        }
    }

    String catchesATypeOfAnotherPackage(Path path) {
        try {
            return Files.readString(path);
        } catch (com.example.errors.Exception e) {
            return "";
        }
    }

    String catchAllThatRethrowsTheSameError(Path path) throws Exception {
        try {
            return Files.readString(path);
        } catch (Exception e) {
            LOGGER.warn("cannot read " + path, e);
            throw e;
        }
    }

    String catchAllThatWrapsTheError(Path path) {
        try {
            return Files.readString(path);
        } catch (Exception e) {
            throw new IllegalStateException("cannot read " + path, e);
        }
    }

    String catchThrowableThatRethrows(Path path) throws Throwable {
        try {
            return Files.readString(path);
        } catch (Throwable t) {
            cleanUp(path);
            throw t;
        }
    }

    String multiCatchThatRethrows(Path path) {
        try {
            return Files.readString(path);
        } catch (Exception | Error e) {
            throw new IllegalStateException(e);
        }
    }

    String catchAllThatRethrowsInABranch(Path path) {
        try {
            return Files.readString(path);
        } catch (Exception e) {
            if (e instanceof IOException) {
                return "";
            }
            throw new IllegalStateException(e);
        }
    }

    String catchAllWithTheFullNameThatRethrows(Path path) {
        try {
            return Files.readString(path);
        } catch (java.lang.Exception e) {
            throw new IllegalStateException(e);
        }
    }

    // A comment that holds the words catch (Exception e) { return ""; } is not code.
    String theWordsInAString() {
        return "try { run(); } catch (Exception e) { return null; }";
    }
}
