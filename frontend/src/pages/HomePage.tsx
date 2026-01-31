import React, { useState, useEffect, useCallback } from 'react';
import { SwipeCard } from '../components/SwipeCard';
import { api } from '../utils/api';
import type { Profile } from '../types';

export function HomePage({ onNavigate }: { onNavigate: (page: string) => void }) {
  const [profiles, setProfiles] = useState<Profile[]>([]);
  const [currentIndex, setCurrentIndex] = useState(0);
  const [isLoading, setIsLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [matchNotification, setMatchNotification] = useState<string | null>(null);

  const loadProfiles = useCallback(async () => {
    try {
      setIsLoading(true);
      setError(null);
      const data = await api.getRecommendations();
      setProfiles(data);
      setCurrentIndex(0);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to load profiles');
    } finally {
      setIsLoading(false);
    }
  }, []);

  useEffect(() => {
    loadProfiles();
  }, [loadProfiles]);

  const handleSwipeLeft = async () => {
    if (currentIndex >= profiles.length) return;
    
    const profile = profiles[currentIndex];
    try {
      await api.createSwipe({
        target_user_id: profile.user_id,
        direction: 'left',
      });
      setCurrentIndex(prev => prev + 1);
    } catch (err) {
      console.error('Failed to record swipe:', err);
      setCurrentIndex(prev => prev + 1);
    }
  };

  const handleSwipeRight = async () => {
    if (currentIndex >= profiles.length) return;
    
    const profile = profiles[currentIndex];
    try {
      const response = await api.createSwipe({
        target_user_id: profile.user_id,
        direction: 'right',
      });
      
      if (response.match) {
        setMatchNotification(`It's a match with ${profile.name}!`);
        setTimeout(() => setMatchNotification(null), 3000);
      }
      
      setCurrentIndex(prev => prev + 1);
    } catch (err) {
      console.error('Failed to record swipe:', err);
      setCurrentIndex(prev => prev + 1);
    }
  };

  if (isLoading) {
    return (
      <div className="flex items-center justify-center h-full">
        <div className="animate-spin rounded-full h-12 w-12 border-4 border-primary-500 border-t-transparent"></div>
      </div>
    );
  }

  if (error) {
    return (
      <div className="flex flex-col items-center justify-center h-full p-8">
        <div className="text-red-500 mb-4">
          <svg className="w-16 h-16" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 8v4m0 4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
          </svg>
        </div>
        <p className="text-gray-700 dark:text-gray-300 mb-4">{error}</p>
        <button
          onClick={loadProfiles}
          className="px-4 py-2 bg-primary-500 text-white rounded-lg hover:bg-primary-600 transition-colors"
        >
          Retry
        </button>
      </div>
    );
  }

  if (currentIndex >= profiles.length) {
    return (
      <div className="flex flex-col items-center justify-center h-full p-8">
        <div className="text-gray-400 mb-4">
          <svg className="w-16 h-16" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M5 3v4M3 5h4M6 17v4m-2-2h4m5-16l2.286 6.857L21 12l-5.714 2.143L13 21l-2.286-6.857L5 12l5.714-2.143L13 3z" />
          </svg>
        </div>
        <h2 className="text-xl font-bold text-gray-900 dark:text-white mb-2">
          No More Profiles
        </h2>
        <p className="text-gray-600 dark:text-gray-400 text-center mb-6">
          You've seen all available profiles. Check back later for new matches!
        </p>
        <button
          onClick={loadProfiles}
          className="px-4 py-2 bg-primary-500 text-white rounded-lg hover:bg-primary-600 transition-colors"
        >
          Refresh
        </button>
      </div>
    );
  }

  return (
    <div className="relative h-full flex flex-col">
      {/* Match notification */}
      {matchNotification && (
        <div className="absolute top-4 left-1/2 transform -translate-x-1/2 z-20 animate-slide-up">
          <div className="bg-green-500 text-white px-6 py-3 rounded-full shadow-lg flex items-center gap-2">
            <svg className="w-6 h-6" fill="currentColor" viewBox="0 0 24 24">
              <path d="M12 21.35l-1.45-1.32C5.4 15.36 2 12.28 2 8.5 2 5.42 4.42 3 7.5 3c1.74 0 3.41.81 4.5 2.09C13.09 3.81 14.76 3 16.5 3 19.58 3 22 5.42 22 8.5c0 3.78-3.4 6.86-8.55 11.54L12 21.35z"/>
            </svg>
            <span className="font-medium">{matchNotification}</span>
          </div>
        </div>
      )}

      {/* Cards container */}
      <div className="flex-1 relative px-4 py-6">
        {profiles.map((profile, index) => (
          <div
            key={profile.id}
            className={`absolute inset-0 ${index === currentIndex ? 'z-10' : index < currentIndex ? 'z-0' : 'z-20'}`}
            style={{ pointerEvents: index === currentIndex ? 'auto' : 'none' }}
          >
            <SwipeCard
              profile={profile}
              onSwipeLeft={handleSwipeLeft}
              onSwipeRight={handleSwipeRight}
              isActive={index === currentIndex}
            />
          </div>
        ))}
      </div>

      {/* Swipe hints */}
      <div className="px-8 py-4 flex justify-between text-sm text-gray-500 dark:text-gray-400">
        <div className="flex items-center gap-2">
          <svg className="w-5 h-5 text-red-500" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M6 18L18 6M6 6l12 12" />
          </svg>
          <span>Pass</span>
        </div>
        <div className="flex items-center gap-2">
          <svg className="w-5 h-5 text-green-500" fill="currentColor" viewBox="0 0 24 24">
            <path d="M12 21.35l-1.45-1.32C5.4 15.36 2 12.28 2 8.5 2 5.42 4.42 3 7.5 3c1.74 0 3.41.81 4.5 2.09C13.09 3.81 14.76 3 16.5 3 19.58 3 22 5.42 22 8.5c0 3.78-3.4 6.86-8.55 11.54L12 21.35z"/>
          </svg>
          <span>Match</span>
        </div>
      </div>
    </div>
  );
}
