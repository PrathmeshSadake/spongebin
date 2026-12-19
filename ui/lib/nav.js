export const sections = [
  { id: 'clean', label: 'Clean', tabs: [['clean', 'Clean up'], ['projects', 'Projects'], ['ai', 'AI tools'], ['history', 'History']] },
  { id: 'apps', label: 'Apps', tabs: [['apps', 'Installed'], ['tools', 'Command line'], ['updates', 'Updates'], ['startup', 'Startup']] },
  { id: 'storage', label: 'Storage', tabs: [['map', 'Map'], ['large', 'Large files'], ['duplicates', 'Duplicates']] },
  { id: 'health', label: 'Health', tabs: [['status', 'Live'], ['network', 'Network'], ['care', 'Maintenance']] },
  { id: 'settings', label: 'Settings', tabs: [['settings', 'Settings']] },
]
export const sectionOf = (view) => sections.find((s) => s.tabs.some(([id]) => id === view))
