// Code that C12 no-any-return-type must leave alone. This file is test data: it is not compiled.

// A return type that is precise, or `unknown`.
export function parse(text: string): unknown {
  return JSON.parse(text);
}

export async function load(id: string): Promise<unknown> {
  return fetch(id);
}

export function names(): string[] {
  return [];
}

export async function done(): Promise<void> {}

// A return type that holds `any` but is not `any`, or `Promise<any>`.
export function list(): any[] {
  return [];
}

export function table(): Record<string, any> {
  return {};
}

export function grid(): Array<any> {
  return [];
}

export function lookup(): Map<string, any> {
  return new Map();
}

export async function loadAll(): Promise<any[]> {
  return [];
}

export async function loadTable(): Promise<Record<string, any>> {
  return {};
}

export function maybe(): any | null {
  return null;
}

// No written return type: the type checker infers it.
export function inferred(text: string) {
  return JSON.parse(text);
}

export const arrow = (text: string) => JSON.parse(text);
export const expression = function (text: string) {
  return JSON.parse(text);
};

// An `any` that is not a return type: a parameter, a variable, a property, a type argument.
export function accept(value: any, later: Promise<any>): void {}

export const store: any = {};
export let counter: any;
export const state = useState<any>(null);

export interface Shape {
  payload: any;
  tags?: Array<any>;
  read(): unknown;
  readLater(): Promise<unknown>;
}

// A function type that returns `any` is a precise form of `any`, not a function.
export type Handler = () => any;
export type Listener = (event: Event) => Promise<any>;
export type Maker = new () => any;

export function subscribe(cb: () => any, listener: (x: string) => any): void {}

export function subscribeLater(cb: () => Promise<any>): void {}

export const handler: () => any = () => 1;

export interface Events {
  on(name: string, cb: (payload: unknown) => any): void;
  handlers: Array<() => any>;
}

// A class with return types that are precise.
export class Store {
  read(key: string): unknown {
    return key;
  }

  async fetchAll(): Promise<unknown[]> {
    return [];
  }

  abstractMember: () => any = () => 1;
}

export abstract class Source {
  abstract next(): unknown;
}

// The word `any` in a comment or in a string: `function f(): any`.
export const text = "function f(): any";
