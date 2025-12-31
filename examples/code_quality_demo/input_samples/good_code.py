# AutoQC-Compliant Code Example


def process_user(user_data: dict) -> dict:
    """
    Validate user data at function boundaries

    AutoQC Compliance:
    1. Descriptive naming
    2. Magic number elimination
    3. Input validation
    4. Intent documentation
    5. Edge case handling
    """
    # Validate user data at boundaries (Practice #3)
    if not user_data:
        return {"status": "error", "message": "Invalid user data", "code": 400}

    # Validate required fields
    MIN_AGE = 18  # Practice #2: Named constant
    MAX_NAME_LENGTH = 50

    required_fields = ["name", "email"]
    for field in required_fields:
        if field not in user_data:
            return {
                "status": "error",
                "message": f"Missing required field: {field}",  # Practice #4: Intent docs
                "code": 400,
            }

    # Validate name length (Practice #3: Input validation)
    name = user_data.get("name", "")
    if len(name) > MAX_NAME_LENGTH:
        return {
            "status": "error",
            "message": f"Name too long (max {MAX_NAME_LENGTH} characters)",
            "code": 400,
        }

    # Validate age (Practice #5: Edge case handling)
    age = user_data.get("age", 0)
    if age < MIN_AGE:
        return {
            "status": "error",
            "message": f"User must be at least {MIN_AGE} years old",
            "code": 400,
        }

    # Validate email format
    email = user_data.get("email", "")
    if "@" not in email or "." not in email:
        return {"status": "error", "message": "Invalid email format", "code": 400}

    # Success case - use early return (Practice #7)
    return {
        "status": "success",
        "message": "User data valid",
        "code": 200,
        "data": {"name": name, "email": email},
    }
