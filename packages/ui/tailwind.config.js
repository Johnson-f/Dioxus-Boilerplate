/** @type {import('tailwindcss').Config} */
module.exports = {
    content: [
      "./src/**/*.{rs,html,css}",
      "../../web/src/**/*.{rs,html,css}",
      "../../desktop/src/**/*.{rs,html,css}",
      "../../mobile/src/**/*.{rs,html,css}",
    ],
    theme: {
      extend: {},
    },
    plugins: [],
  }