import { invoke } from "@tauri-apps/api/core";
import "./App.css";

function App() {

  async function sendEvent() {
    await invoke('emit_event', { id: 1, payload: "Hello from React!" });
  }

  return (
    <main className="container">
      <h1>Welcome to Tauri + React</h1>

      <form
        className="row"
        onSubmit={(e) => {
          e.preventDefault();
          sendEvent();
        }}
      >
        <button type="submit">Invoke Event</button>
      </form>
    </main>
  );
}

export default App;
