import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type Message = { id: number; text: string; is_deleted: boolean };

export default function App() {
  const [msgs, setMsgs] = useState<Message[]>([]);

  useEffect(() => {
    invoke<Message[]>("get_messages").then(setMsgs);
  }, []);

  return (
    <div className="bg-[#0e1014] text-white h-screen p-4">
      {msgs.map((m) => <div key={m.id}>{m.text}</div>)}
    </div>
  );
}
