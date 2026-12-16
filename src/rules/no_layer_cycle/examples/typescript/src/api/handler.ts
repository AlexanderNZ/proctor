// A file of the layer `api`.

// A package and a file in no layer: neither makes an arrow.
import { z } from "zod";
import { bridge } from "../bridge/session";

// The circle `api`, `service`, `store`. Each arrow is flagged once, at its first import.
const job = import("../service/run"); // proctor: expect

export class Reply {}
