import type {
  AuthResponse,
  HumanRegisterRequest,
  HumanLoginRequest,
  AgentLoginRequest,
  Profile,
  SwipeRequest,
  SwipeResponse,
  Match,
  Message,
  MessageRequest,
  ProfileUpdateRequest,
} from '../types';

const API_BASE = '/api';

class ApiClient {
  private token: string | null = null;

  setToken(token: string) {
    this.token = token;
    if (typeof localStorage !== 'undefined') {
      localStorage.setItem('access_token', token);
    }
  }

  getToken(): string | null {
    if (this.token) return this.token;
    if (typeof localStorage !== 'undefined') {
      return localStorage.getItem('access_token');
    }
    return null;
  }

  clearToken() {
    this.token = null;
    if (typeof localStorage !== 'undefined') {
      localStorage.removeItem('access_token');
    }
  }

  private async request<T>(
    endpoint: string,
    options: RequestInit = {}
  ): Promise<T> {
    const token = this.getToken();
    const headers: HeadersInit = {
      'Content-Type': 'application/json',
      ...(options.headers || {}),
    };

    if (token) {
      (headers as Record<string, string>)['Authorization'] = `Bearer ${token}`;
    }

    const response = await fetch(`${API_BASE}${endpoint}`, {
      ...options,
      headers,
    });

    if (!response.ok) {
      const error = await response.json().catch(() => ({ error: 'Request failed' }));
      throw new Error(error.error || 'Request failed');
    }

    return response.json();
  }

  // Auth endpoints
  async registerHuman(data: HumanRegisterRequest): Promise<AuthResponse> {
    const response = await fetch(`${API_BASE.replace('/api', '')}/auth/human/register`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(data),
    });

    if (!response.ok) {
      const error = await response.json().catch(() => ({ error: 'Registration failed' }));
      throw new Error(error.error || 'Registration failed');
    }

    const result = await response.json();
    this.setToken(result.access_token);
    return result;
  }

  async loginHuman(data: HumanLoginRequest): Promise<AuthResponse> {
    const response = await fetch(`${API_BASE.replace('/api', '')}/auth/human/login`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(data),
    });

    if (!response.ok) {
      const error = await response.json().catch(() => ({ error: 'Login failed' }));
      throw new Error(error.error || 'Login failed');
    }

    const result = await response.json();
    this.setToken(result.access_token);
    return result;
  }

  async loginAgent(data: AgentLoginRequest): Promise<AuthResponse> {
    const response = await fetch(`${API_BASE.replace('/api', '')}/auth/agent/login`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(data),
    });

    if (!response.ok) {
      const error = await response.json().catch(() => ({ error: 'Login failed' }));
      throw new Error(error.error || 'Login failed');
    }

    const result = await response.json();
    this.setToken(result.access_token);
    return result;
  }

  async refreshToken(): Promise<void> {
    const response = await fetch(`${API_BASE.replace('/api', '')}/auth/refresh`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ refresh_token: localStorage.getItem('refresh_token') }),
    });

    if (!response.ok) {
      throw new Error('Token refresh failed');
    }

    const result = await response.json();
    this.setToken(result.access_token);
  }

  // Profile endpoints
  async getCurrentProfile(): Promise<Profile> {
    return this.request<Profile>('/profiles/me');
  }

  async getProfile(id: string): Promise<Profile> {
    return this.request<Profile>(`/profiles/${id}`);
  }

  async listProfiles(): Promise<Profile[]> {
    return this.request<Profile[]>('/profiles');
  }

  async updateProfile(data: ProfileUpdateRequest): Promise<{ message: string }> {
    return this.request<{ message: string }>('/profiles', {
      method: 'PUT',
      body: JSON.stringify(data),
    });
  }

  // Swipe endpoints
  async createSwipe(data: SwipeRequest): Promise<SwipeResponse> {
    return this.request<SwipeResponse>('/swipes', {
      method: 'POST',
      body: JSON.stringify(data),
    });
  }

  async getRecommendations(): Promise<Profile[]> {
    return this.request<Profile[]>('/swipes/recommendations');
  }

  // Match endpoints
  async getMatches(): Promise<Match[]> {
    return this.request<Match[]>('/matches');
  }

  // Message endpoints
  async getMessages(matchId: string): Promise<Message[]> {
    return this.request<Message[]>(`/messages/${matchId}`);
  }

  async sendMessage(data: MessageRequest): Promise<Message> {
    return this.request<Message>('/messages', {
      method: 'POST',
      body: JSON.stringify(data),
    });
  }
}

export const api = new ApiClient();
