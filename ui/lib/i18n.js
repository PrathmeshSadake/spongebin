import { app } from './state.svelte.js'

// Keyed by the English text. Anything missing falls back to English.
const hi = {
  Clean: 'सफ़ाई', Projects: 'प्रोजेक्ट', Apps: 'ऐप्स', 'Disk map': 'डिस्क मैप', 'Large files': 'बड़ी फ़ाइलें', Care: 'देखभाल', Status: 'स्थिति',
  History: 'इतिहास', Settings: 'सेटिंग्स', Scan: 'स्कैन करें', 'Scan again': 'फिर से स्कैन करें', 'Scanning…': 'स्कैन हो रहा है…',
  'Review and clean': 'देखें और साफ़ करें', free: 'ख़ाली', 'free after cleaning': 'सफ़ाई के बाद ख़ाली', Selected: 'चुना गया',
  'Delete node_modules in every project': 'हर प्रोजेक्ट से node_modules हटाएँ', Cancel: 'रद्द करें', Done: 'हो गया', 'Put back': 'वापस रखें',
  'Empty Trash': 'ट्रैश ख़ाली करें', 'Move to Trash': 'ट्रैश में डालें', 'Delete permanently': 'हमेशा के लिए हटाएँ',
  Browsers: 'ब्राउज़र', 'App caches': 'ऐप कैश', 'Developer tools': 'डेवलपर टूल', 'AI tools': 'एआई टूल', System: 'सिस्टम', Installers: 'इंस्टॉलर',
  'Leftovers from removed apps': 'हटाए गए ऐप्स की बची फ़ाइलें', Privacy: 'निजता', 'Kept apart': 'अलग रखा गया', Uninstall: 'अनइंस्टॉल करें',
  'Run selected': 'चुने हुए चलाएँ', 'Check for updates': 'अपडेट देखें', Language: 'भाषा', Appearance: 'दिखावट', 'Protected folders': 'सुरक्षित फ़ोल्डर',
  'Project folders': 'प्रोजेक्ट फ़ोल्डर', 'Add folder': 'फ़ोल्डर जोड़ें', Remove: 'हटाएँ', Processor: 'प्रोसेसर', Memory: 'मेमोरी', Disk: 'डिस्क', Network: 'नेटवर्क', Battery: 'बैटरी',
}
export const t = (s) => (app.settings?.language === 'hi' && hi[s]) || s
