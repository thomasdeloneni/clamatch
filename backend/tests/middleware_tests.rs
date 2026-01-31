#[cfg(test)]
mod tests {
    use super::*;
    use crate::middleware::{sanitize_input, validate_email, validate_password};
    use crate::config::Config;

    #[test]
    fn test_sanitize_input_removes_html() {
        let input = "Hello <script>alert('xss')</script> World";
        let result = sanitize_input(input);
        assert!(!result.contains("<script>"));
        assert!(!result.contains("</script>"));
        assert_eq!(result, "Hello alert('xss') World");
    }

    #[test]
    fn test_sanitize_input_removes_quotes() {
        let input = "Test \"quoted\" 'single' & ampersand";
        let result = sanitize_input(input);
        assert!(!result.contains("\""));
        assert!(!result.contains("'"));
        assert!(!result.contains("&"));
    }

    #[test]
    fn test_validate_email_valid() {
        assert!(validate_email("test@example.com"));
        assert!(validate_email("user.name@domain.co.uk"));
        assert!(validate_email("user+tag@example.org"));
    }

    #[test]
    fn test_validate_email_invalid() {
        assert!(!validate_email("invalid"));
        assert!(!validate_email("invalid@"));
        assert!(!validate_email("@domain.com"));
        assert!(!validate_email("user@"));
    }

    #[test]
    fn test_validate_password_valid() {
        assert!(validate_password("SecurePass1").is_ok());
        assert!(validate_password("MyStr0ngP@ssword").is_ok());
    }

    #[test]
    fn test_validate_password_invalid_short() {
        assert!(validate_password("Short1").is_err());
    }

    #[test]
    fn test_validate_password_invalid_no_uppercase() {
        assert!(validate_password("lowercase1").is_err());
    }

    #[test]
    fn test_validate_password_invalid_no_lowercase() {
        assert!(validate_password("UPPERCASE1").is_err());
    }

    #[test]
    fn test_validate_password_invalid_no_digit() {
        assert!(validate_password("NoDigits!").is_err());
    }

    #[test]
    fn test_config_defaults() {
        let config = Config::from_env().unwrap();
        assert_eq!(config.server.port, 8080);
        assert_eq!(config.jwt.access_token_expiry, 900);
        assert_eq!(config.security.rate_limit_requests, 100);
    }
}
