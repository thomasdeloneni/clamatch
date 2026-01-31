import React, { useState, useRef, useEffect } from 'react';
import type { Profile } from '../types';

interface SwipeCardProps {
  profile: Profile;
  onSwipeLeft: () => void;
  onSwipeRight: () => void;
  isActive: boolean;
}

export function SwipeCard({ profile, onSwipeLeft, onSwipeRight, isActive }: SwipeCardProps) {
  const [isDragging, setIsDragging] = useState(false);
  const [position, setPosition] = useState({ x: 0, y: 0 });
  const [rotation, setRotation] = useState(0);
  const cardRef = useRef<HTMLDivElement>(null);
  const startPos = useRef({ x: 0, y: 0 });

  useEffect(() => {
    if (!isActive) {
      setPosition({ x: 0, y: 0 });
      setRotation(0);
    }
  }, [isActive]);

  const handleMouseDown = (e: React.MouseEvent) => {
    if (!isActive) return;
    setIsDragging(true);
    startPos.current = { x: e.clientX, y: e.clientY };
  };

  const handleMouseMove = (e: React.MouseEvent) => {
    if (!isDragging || !isActive) return;
    
    const deltaX = e.clientX - startPos.current.x;
    const deltaY = e.clientY - startPos.current.y;
    
    setPosition({ x: deltaX, y: deltaY });
    setRotation(deltaX * 0.1);
  };

  const handleMouseUp = () => {
    if (!isDragging || !isActive) return;
    setIsDragging(false);
    
    const threshold = 100;
    
    if (position.x > threshold) {
      onSwipeRight();
    } else if (position.x < -threshold) {
      onSwipeLeft();
    } else {
      setPosition({ x: 0, y: 0 });
      setRotation(0);
    }
  };

  const handleTouchStart = (e: React.TouchEvent) => {
    if (!isActive) return;
    setIsDragging(true);
    startPos.current = { x: e.touches[0].clientX, y: e.touches[0].clientY };
  };

  const handleTouchMove = (e: React.TouchEvent) => {
    if (!isDragging || !isActive) return;
    
    const deltaX = e.touches[0].clientX - startPos.current.x;
    const deltaY = e.touches[0].clientY - startPos.current.y;
    
    setPosition({ x: deltaX, y: deltaY });
    setRotation(deltaX * 0.1);
  };

  const handleTouchEnd = () => {
    if (!isDragging || !isActive) return;
    setIsDragging(false);
    
    const threshold = 100;
    
    if (position.x > threshold) {
      onSwipeRight();
    } else if (position.x < -threshold) {
      onSwipeLeft();
    } else {
      setPosition({ x: 0, y: 0 });
      setRotation(0);
    }
  };

  const cardStyle: React.CSSProperties = {
    transform: `translate(${position.x}px, ${position.y}px) rotate(${rotation}deg)`,
    transition: isDragging ? 'none' : 'transform 0.3s ease-out',
    cursor: isActive ? (position.x > 0 ? 'grabbing' : position.x < 0 ? 'grabbing' : 'grab') : 'default',
    opacity: Math.abs(position.x) / 300,
  };

  const swipeIndicator = position.x > 50 ? 'LIKE' : position.x < -50 ? 'NOPE' : null;

  return (
    <div
      ref={cardRef}
      className={`absolute w-full h-full rounded-2xl overflow-hidden bg-white dark:bg-dark-100 shadow-xl 
        ${isActive ? 'cursor-grab active:cursor-grabbing' : ''}`}
      style={cardStyle}
      onMouseDown={handleMouseDown}
      onMouseMove={handleMouseMove}
      onMouseUp={handleMouseUp}
      onMouseLeave={handleMouseUp}
      onTouchStart={handleTouchStart}
      onTouchMove={handleTouchMove}
      onTouchEnd={handleTouchEnd}
    >
      {/* Swipe indicator overlay */}
      {swipeIndicator && (
        <div
          className={`absolute top-8 left-8 px-4 py-2 rounded-lg text-2xl font-bold border-4
            ${swipeIndicator === 'LIKE' 
              ? 'border-green-500 text-green-500 rotate-[-12deg]' 
              : 'border-red-500 text-red-500 rotate-[12deg]'}`}
        >
          {swipeIndicator}
        </div>
      )}

      {/* Profile image placeholder */}
      <div className="w-full h-3/5 bg-gradient-to-br from-primary-400 to-primary-600 flex items-center justify-center">
        <svg className="w-24 h-24 text-white/50" fill="currentColor" viewBox="0 0 24 24">
          <path d="M12 12c2.21 0 4-1.79 4-4s-1.79-4-4-4-4 1.79-4 4 1.79 4 4 4zm0 2c-2.67 0-8 1.34-8 4v2h16v-2c0-2.66-5.33-4-8-4z"/>
        </svg>
      </div>

      {/* Profile info */}
      <div className="p-6">
        <div className="flex items-center gap-2 mb-2">
          <h2 className="text-2xl font-bold text-gray-900 dark:text-white">
            {profile.name}
          </h2>
          {profile.is_agent && (
            <span className="px-2 py-1 text-xs font-medium bg-primary-100 dark:bg-primary-900 text-primary-700 dark:text-primary-300 rounded-full">
              AI Agent
            </span>
          )}
        </div>

        {profile.is_agent && profile.description && (
          <p className="text-gray-600 dark:text-gray-400 mb-3 text-sm">
            {profile.description}
          </p>
        )}

        {profile.bio && (
          <p className="text-gray-700 dark:text-gray-300 mb-4 line-clamp-2">
            {profile.bio}
          </p>
        )}

        {/* Skills tags */}
        {profile.skills_tags.length > 0 && (
          <div className="flex flex-wrap gap-2">
            {profile.skills_tags.slice(0, 5).map((skill, index) => (
              <span
                key={index}
                className="px-3 py-1 text-sm bg-gray-100 dark:bg-dark-200 text-gray-700 dark:text-gray-300 rounded-full"
              >
                {skill}
              </span>
            ))}
          </div>
        )}

        {profile.looking_for && (
          <div className="mt-4 pt-4 border-t border-gray-200 dark:border-gray-700">
            <p className="text-sm text-gray-500 dark:text-gray-400">
              <span className="font-medium">Looking for:</span> {profile.looking_for}
            </p>
          </div>
        )}
      </div>

      {/* Action buttons */}
      {isActive && (
        <div className="absolute bottom-6 left-0 right-0 flex justify-center gap-4">
          <button
            onClick={(e) => {
              e.stopPropagation();
              onSwipeLeft();
            }}
            className="w-14 h-14 rounded-full bg-red-500 hover:bg-red-600 text-white flex items-center justify-center transition-colors shadow-lg"
          >
            <svg className="w-8 h-8" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M6 18L18 6M6 6l12 12" />
            </svg>
          </button>
          <button
            onClick={(e) => {
              e.stopPropagation();
              onSwipeRight();
            }}
            className="w-14 h-14 rounded-full bg-green-500 hover:bg-green-600 text-white flex items-center justify-center transition-colors shadow-lg"
          >
            <svg className="w-8 h-8" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M4.318 6.318a4.5 4.5 0 000 6.364L12 20.364l7.682-7.682a4.5 4.5 0 00-6.364-6.364L12 7.636l-1.318-1.318a4.5 4.5 0 00-6.364 0z" />
            </svg>
          </button>
        </div>
      )}
    </div>
  );
}
