export interface ManagedServer {
    id: string
    name: string
  
    rootDirectory: string
    binariesDirectory: string
    dataDirectory: string
  
    projectName: string
    description: string
    tags: string
    locale: string
    maxClients: number
  
    gamePort: number
    txAdminPort: number
  
    artifactUrl: string
  
    status: string
    processId: number | null
    lastError: string | null
  
    createdAt: number
  }