// A file in no layer: no list applies to it. It also keeps each entry of the lists alive, as
// the design asks: an entry must match an import somewhere in the repository.
import { Component } from "@angular/core";
import React from "react";
import $ from "jquery";
import _ from "lodash";
import fp from "lodash/fp";
import fs = require("fs");
