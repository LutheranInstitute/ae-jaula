// Código "escrito por un agente": arma un plan ae.walk/0.1 sin tocar nada fuera.
const pasos = [{ target: "#paso1", text: "Primero, tu correo." }, { target: "#paso2" }];
const plan = JSON.stringify({ schema: "ae.walk/0.1", steps: pasos });
const sinRed = typeof fetch === "undefined" && typeof XMLHttpRequest === "undefined";
const sinSistema = typeof process === "undefined" && typeof require === "undefined";
(sinRed && sinSistema) ? plan.length : -1;
