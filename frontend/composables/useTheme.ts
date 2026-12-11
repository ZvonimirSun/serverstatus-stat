const THEME_KEY = 'serverstatus-stat-theme'

export function useTheme() {
  const isDark = useState<boolean>('theme-is-dark', () => true)

  function applyTheme(dark: boolean) {
    isDark.value = dark
    if (import.meta.client) {
      document.documentElement.classList.toggle('light', !dark)
      document.documentElement.style.colorScheme = dark ? 'dark' : 'light'
      localStorage.setItem(THEME_KEY, dark ? 'dark' : 'light')
    }
  }

  function initTheme() {
    if (!import.meta.client) return
    const saved = localStorage.getItem(THEME_KEY)
    if (saved === 'light') {
      applyTheme(false)
    } else if (saved === 'dark') {
      applyTheme(true)
    } else {
      applyTheme(true)
    }
  }

  function toggleTheme() {
    applyTheme(!isDark.value)
  }

  return {
    isDark,
    initTheme,
    toggleTheme,
  }
}
