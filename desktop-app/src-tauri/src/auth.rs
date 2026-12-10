use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};

pub struct SessionAuth {
    hash: String,
}

impl SessionAuth {
    pub fn new(plain_password: &str) -> Self {
        let salt = SaltString::generate(&mut OsRng);
        let hash = Argon2::default()
            .hash_password(plain_password.as_bytes(), &salt)
            .expect("Error generando hash")
            .to_string();
        Self { hash }
    }

    pub fn verify(&self, attempt: &str) -> bool {
        let parsed = match PasswordHash::new(&self.hash) {
            Ok(h) => h,
            Err(_) => return false,
        };
        Argon2::default()
            .verify_password(attempt.as_bytes(), &parsed)
            .is_ok()
    }
}
