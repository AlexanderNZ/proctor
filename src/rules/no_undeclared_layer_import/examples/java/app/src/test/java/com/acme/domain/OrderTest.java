package com.acme.domain;

import com.acme.web.Session; // proctor: expect

public class OrderTest {
    // Order is in the package of this file, and it sits under another source root.
    private final Order order = new Order();
}
