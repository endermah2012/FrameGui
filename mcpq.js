// Tiny MCP stdio client for pi-web-access-mcp.
// Usage: node mcpq.js list
//        node mcpq.js call <toolName> '<json-args>'
import { spawn } from "node:child_process";

const [mode, name, argsJson] = process.argv.slice(2);
const child = spawn(
  process.execPath,
  [process.env.USERPROFILE + "/.pi/agent/npm/node_modules/pi-web-access/dist/mcp-cli.js"],
  { stdio: ["pipe", "pipe", "pipe"], shell: false }
);

let buf = "";
const pending = new Map();
let nextId = 1;
child.stdout.on("data", (d) => {
  buf += d.toString();
  let i;
  while ((i = buf.indexOf("\n")) >= 0) {
    const line = buf.slice(0, i).trim();
    buf = buf.slice(i + 1);
    if (!line) continue;
    let msg;
    try { msg = JSON.parse(line); } catch { continue; }
    if (msg.id && pending.has(msg.id)) {
      const { resolve } = pending.get(msg.id);
      pending.delete(msg.id);
      resolve(msg);
    }
  }
});
child.stderr.on("data", () => {});

const send = (method, params) =>
  new Promise((resolve) => {
    const id = nextId++;
    pending.set(id, { resolve });
    child.stdin.write(JSON.stringify({ jsonrpc: "2.0", id, method, params }) + "\n");
  });

const init = await send("initialize", {
  protocolVersion: "2024-11-05",
  capabilities: {},
  clientInfo: { name: "pi-framegui-dev", version: "0.0.0" },
});
child.stdin.write(JSON.stringify({ jsonrpc: "2.0", method: "notifications/initialized" }) + "\n");

if (mode === "list") {
  const res = await send("tools/list", {});
  const tools = res.result?.tools || [];
  console.log(tools.map((t) => t.name).join("\n"));
} else if (mode === "call") {
  const res = await send("tools/call", { name, arguments: JSON.parse(argsJson || "{}") });
  const content = res.result?.content || [];
  for (const c of content) {
    if (c.type === "text") console.log(c.text);
  }
  if (res.result?.isError) console.error("ERROR");
}
child.kill();
process.exit(0);
setTimeout(() => {}, 100);