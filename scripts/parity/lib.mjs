export const res = (status, body, extra = {}) => ({ status, body, ...extra });

const route = (method) => (path, response) => ({ method, path, response });

export const get = route("GET");
export const post = route("POST");

export const c = (tool, args = {}, routes = [], label = "") => ({ tool, args, routes, label });

export const raw = (tool, rawArgs, routes = [], label = "") => ({
  tool,
  args: undefined,
  rawArgs,
  routes,
  label,
});

export const json = (text) => res(200, text, { type: "application/json" });

export const API = "/api/v2";
export const CRUD = `${API}/cruddb`;
