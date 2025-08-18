// import { } from './test.ts'

console.log("Hello from nodejs!!" + process.version);


globalThis.handleEvt = (id: number, payload: string) => {
    console.log(`Handling event ${id} with payload: ${payload}`);
}
