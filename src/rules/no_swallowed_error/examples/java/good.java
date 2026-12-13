// Code that R1 no-swallowed-error must leave alone. This file is test data: it
// is not compiled.

import java.io.IOException;
import java.io.UncheckedIOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Optional;

class Good {
    void rethrowsAsAnotherException(Path path) {
        try {
            Files.delete(path);
        } catch (IOException e) {
            throw new UncheckedIOException(e);
        }
    }

    void broadCatchThatRethrows(Path path) {
        try {
            Files.delete(path);
        } catch (Exception e) {
            log.error("cannot delete {}", path, e);
            throw new IllegalStateException("cannot delete " + path, e);
        }
    }

    void broadCatchOfThrowableThatRethrowsTheSameError(Runnable job) throws Throwable {
        try {
            job.run();
        } catch (Throwable t) {
            cleanUp();
            throw t;
        }
    }

    void broadCatchThatRethrowsOnlyForOneCase(Path path) throws Exception {
        try {
            Files.delete(path);
        } catch (Exception e) {
            if (isFatal(e)) {
                throw e;
            }
            failed = true;
        }
    }

    Optional<String> narrowCatchThatHandlesTheError(Path path) {
        try {
            return Optional.of(Files.readString(path));
        } catch (IOException e) {
            return Optional.empty();
        }
    }

    void narrowCatchThatLogsAndHandlesTheError(Path path) {
        try {
            Files.delete(path);
        } catch (IOException e) {
            log.warn("cannot delete {}", path, e);
            failed = true;
        }
    }

    void narrowCatchThatLogsAndRethrows(Path path) {
        try {
            Files.delete(path);
        } catch (IOException e) {
            e.printStackTrace();
            throw new UncheckedIOException(e);
        }
    }

    int exceptionTypesWhoseNameOnlyStartsWithException(Path path) {
        try {
            return Files.readAllBytes(path).length;
        } catch (ExceptionInInitializerError e) {
            return -1;
        }
    }

    int exceptionTypeInAnotherPackage(Path path) {
        try {
            return Files.readAllBytes(path).length;
        } catch (org.example.Exception e) {
            return -1;
        } catch (IOException e) {
            return -2;
        }
    }

    void logsOutsideAHandler(Path path) {
        log.info("deleting {}", path);
        System.out.println("deleting " + path);
    }

    void emptyBlocksThatAreNotHandlers(Path path) throws IOException {
        if (path == null) {
        }
        try {
            Files.delete(path);
        } finally {
        }
    }

    String broadCatchThatReturnsAFallback(Path path) {
        try {
            return Files.readString(path);
        } catch (Exception e) {
            return "";
        }
    }

    void broadCatchOfThrowableThatSetsAnErrorState(Runnable job) {
        try {
            job.run();
        } catch (Throwable t) {
            failed = true;
        }
    }

    void broadCatchInAMultiCatchThatSetsAnErrorState(Path path) {
        try {
            Files.delete(path);
        } catch (IOException | Exception e) {
            failed = true;
        }
    }

    void broadCatchWithTheFullNameThatSetsAnErrorState(Path path) {
        try {
            Files.delete(path);
        } catch (java.lang.Exception e) {
            failed = true;
        }
    }

    void broadCatchThatLogsAndRecordsTheFailure(Path path) {
        try {
            Files.delete(path);
        } catch (Exception e) {
            log.error("cannot delete", e);
            failed = true;
        }
    }

    void broadCatchAfterANarrowOneThatRethrows(Path path) {
        try {
            Files.delete(path);
        } catch (IOException e) {
            throw new IllegalStateException(e);
        } catch (Exception e) {
            failed = true;
        }
    }

    void broadCatchInTryWithResourcesThatSetsAnErrorState(Path path) throws IOException {
        try (var in = Files.newInputStream(path)) {
            in.read();
        } catch (Exception e) {
            failed = true;
        }
    }
}
