// A comment that holds `import x from "react"` is not an import.
import { a } from "./react";
import { b } from "../web/react/index";
import { c } from "react-dom";
import { d } from "reactive-streams";
import { e } from "node:fs";
import React from "react"; // proctor: expect
import { jsx } from "react/jsx-runtime"; // proctor: expect
import _ from "lodash"; // proctor: expect
import type { Dictionary } from "lodash"; // proctor: expect
import fp from "lodash/fp"; // proctor: expect
import "lodash/polyfill"; // proctor: expect
export { merge } from "lodash/merge"; // proctor: expect
import fs = require("fs"); // proctor: expect
import { Component } from "@angular/core"; // proctor: expect

const sub = require("react/sub"); // proctor: expect
const lazy = import("react"); // proctor: expect
const text = 'import x from "react"';
const computed = import(text);
import { up } from "..";
