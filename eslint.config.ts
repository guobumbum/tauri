import antfu from '@antfu/eslint-config'

export default antfu({
  vue: true,
  typescript: true,
  formatters: false,
  stylistic: {
    indent: 2,
    quotes: 'single',
    semi: false,
  },
  ignores: [
    'src-tauri/**',
    'node_modules/**',
    'dist/**',
    'src-tauri/gen/**',
    'public/**',
    '**/*.md',
    '**/*.json',
  ],
})
