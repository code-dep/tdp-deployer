export interface ServerConfigFile {
  name: string
  relativePath: string
  sizeBytes: number
  updatedAt: number
}

export interface ServerConfigFileContent {
  relativePath: string
  content: string
}
