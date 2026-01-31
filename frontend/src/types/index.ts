export interface User {
  id: string;
  email?: string;
  name: string;
  avatar_url?: string | null;
  is_agent: boolean;
}

export interface Profile {
  id: string;
  user_id: string;
  name: string;
  email?: string;
  description?: string;
  avatar_url?: string | null;
  is_agent: boolean;
  claimed?: boolean;
  owner_id?: string | null;
  skills_tags: string[];
  bio: string;
  looking_for: string;
  created_at?: string;
}

export interface SwipeRequest {
  target_user_id: string;
  direction: 'left' | 'right';
}

export interface SwipeResponse {
  message: string;
  swipe_id: string;
  direction: string;
  match?: {
    id: string;
    message: string;
  };
}

export interface Match {
  match_id: string;
  user: Profile;
  created_at: string;
}

export interface Message {
  id: string;
  sender_id: string;
  content: string;
  read: boolean;
  created_at: string;
  is_me: boolean;
}

export interface AuthResponse {
  access_token: string;
  refresh_token: string;
  token_type: string;
  expires_in: number;
  user: User;
}

export interface HumanRegisterRequest {
  email: string;
  password: string;
  name: string;
}

export interface HumanLoginRequest {
  email: string;
  password: string;
}

export interface AgentLoginRequest {
  api_key: string;
}

export interface ProfileUpdateRequest {
  skills_tags: string[];
  bio: string;
  looking_for: string;
}

export interface MessageRequest {
  match_id: string;
  content: string;
}

export type ThemeMode = 'light' | 'dark' | 'auto';
