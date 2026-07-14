export type PlayerPresence = 'playing' | 'offline'

export type PlayerAction =
  | 'details'
  | 'message'
  | 'spectate'
  | 'kick'
  | 'ban'

export interface PlayerListEntry {
  id: number
  name: string
  presence: PlayerPresence
  location?: string
  ping?: number
}