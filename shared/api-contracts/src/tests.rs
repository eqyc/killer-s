#[cfg(test)]
mod tests {
    use crate::dtos::UserProfileDto;

    #[test]
    fn test_dto_serialization() {
        let dto = UserProfileDto {
            id: "123".to_string(),
            name: "Alice".to_string(),
            email: "alice@example.com".to_string(),
        };

        let json = serde_json::to_string(&dto).unwrap();
        assert!(json.contains("Alice"));

        let decoded: UserProfileDto = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded.name, "Alice");
    }
}
