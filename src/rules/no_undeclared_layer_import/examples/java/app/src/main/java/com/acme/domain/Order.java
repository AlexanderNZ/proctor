package com.acme.domain;

import com.acme.shared.Money;
import com.acme.web.Session; // proctor: expect
import com.acme.web.Session.Token; // proctor: expect
import static com.acme.web.Session.DEFAULT_TIMEOUT; // proctor: expect
import com.acme.web.view.*; // proctor: expect
import com.acme.bridge.Adapter; // proctor: expect
import java.util.List;
import org.springframework.stereotype.Component;

// import com.acme.web.Session;

/**
 * An order. The text com.acme.web.Session and {@code import com.acme.web.view.Page;} is only
 * words here.
 */
@Component
public class Order {
    private static final String TEXT = "import com.acme.web.Session;";

    // A type of the package of this file needs no import.
    private final Customer customer = new Customer();
    private final Money total = new Money();
    private final List<String> notes = List.of();

    // A full name in the code needs no import, and it leads to the file as an import does.
    private final com.acme.web.Session session = null; // proctor: expect
    private final int timeout = com.acme.web.Session.DEFAULT_TIMEOUT; // proctor: expect

    // Near misses: a variable named like the first part of a package, where no file matches,
    // a full name in a comment (com.acme.web.Session) and in a string.
    private int size(String com) {
        String text = "com.acme.web.Session";
        return com.length() + text.length();
    }
}
