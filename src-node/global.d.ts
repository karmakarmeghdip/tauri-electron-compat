declare global {
    // Add handleEvt to the global scope
    var handleEvt: (id: number, payload: string) => void;
}