#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::*;
    use chrono::NaiveDateTime;
    use uuid::Uuid;

    #[test]
    fn test_user_model() {
        let now = NaiveDateTime::from_timestamp_opt(1699000000, 0).unwrap();
        let user = User {
            id: Uuid::new_v4(),
            email: "test@example.com".to_string(),
            password_hash: "hash123".to_string(),
            name: "Test User".to_string(),
            avatar_url: Some("https://example.com/avatar.png".to_string()),
            created_at: now,
            updated_at: None,
        };

        assert_eq!(user.email, "test@example.com");
        assert_eq!(user.name, "Test User");
        assert!(user.avatar_url.is_some());
    }

    #[test]
    fn test_agent_model() {
        let now = NaiveDateTime::from_timestamp_opt(1699000000, 0).unwrap();
        let agent = Agent {
            id: Uuid::new_v4(),
            name: "Test Agent".to_string(),
            description: "A test AI agent".to_string(),
            owner_id: Some(Uuid::new_v4()),
            api_key: "sk-1234567890abcdef".to_string(),
            claimed: true,
            created_at: now,
        };

        assert_eq!(agent.name, "Test Agent");
        assert!(agent.claimed);
        assert!(agent.owner_id.is_some());
    }

    #[test]
    fn test_profile_model() {
        let now = NaiveDateTime::from_timestamp_opt(1699000000, 0).unwrap();
        let profile = Profile {
            id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            is_agent: false,
            skills_tags: "[\"rust\", \"react\", \"typescript\"]".to_string(),
            bio: "A passionate developer".to_string(),
            looking_for: "Interesting projects".to_string(),
            created_at: now,
            updated_at: None,
        };

        assert!(!profile.is_agent);
        assert!(profile.skills_tags.contains("rust"));
    }

    #[test]
    fn test_swipe_model() {
        let now = NaiveDateTime::from_timestamp_opt(1699000000, 0).unwrap();
        let swipe = Swipe {
            id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            target_user_id: Uuid::new_v4(),
            direction: "right".to_string(),
            created_at: now,
        };

        assert_eq!(swipe.direction, "right");
        assert_ne!(swipe.user_id, swipe.target_user_id);
    }

    #[test]
    fn test_match_model() {
        let now = NaiveDateTime::from_timestamp_opt(1699000000, 0).unwrap();
        let match_obj = Match {
            id: Uuid::new_v4(),
            user1_id: Uuid::new_v4(),
            user2_id: Uuid::new_v4(),
            status: "accepted".to_string(),
            created_at: now,
            updated_at: None,
        };

        assert_eq!(match_obj.status, "accepted");
        assert_ne!(match_obj.user1_id, match_obj.user2_id);
    }

    #[test]
    fn test_message_model() {
        let now = NaiveDateTime::from_timestamp_opt(1699000000, 0).unwrap();
        let message = Message {
            id: Uuid::new_v4(),
            match_id: Uuid::new_v4(),
            sender_id: Uuid::new_v4(),
            content: "Hello, world!".to_string(),
            read: false,
            created_at: now,
        };

        assert_eq!(message.content, "Hello, world!");
        assert!(!message.read);
    }

    #[test]
    fn test_human_register_request_serde() {
        let req = HumanRegisterRequest {
            email: "test@example.com".to_string(),
            password: "SecurePass123".to_string(),
            name: "Test User".to_string(),
        };

        let json = serde_json::to_string(&req).unwrap();
        let decoded: HumanRegisterRequest = serde_json::from_str(&json).unwrap();

        assert_eq!(decoded.email, req.email);
        assert_eq!(decoded.name, req.name);
    }

    #[test]
    fn test_swipe_request_serde() {
        let target_id = Uuid::new_v4();
        let req = SwipeRequest {
            target_user_id: target_id,
            direction: "right".to_string(),
        };

        let json = serde_json::to_string(&req).unwrap();
        let decoded: SwipeRequest = serde_json::from_str(&json).unwrap();

        assert_eq!(decoded.target_user_id, target_id);
        assert_eq!(decoded.direction, "right");
    }
}
