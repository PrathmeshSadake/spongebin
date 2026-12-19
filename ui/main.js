import { mount } from 'svelte'
// Bundled so the app looks the same everywhere and never asks the network for a font.
import '@fontsource-variable/inter/index.css'
import '@fontsource-variable/montserrat/index.css'
import './app.css'
import App from './App.svelte'

mount(App, { target: document.getElementById('app') })
