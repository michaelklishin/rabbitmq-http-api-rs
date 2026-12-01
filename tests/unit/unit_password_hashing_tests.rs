// Copyright (C) 2023-2025 RabbitMQ Core Team (teamrabbitmq@gmail.com)
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
// http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

use rabbitmq_http_client::password_hashing::{
    base64_encoded_salted_password_hash_sha256, base64_encoded_salted_password_hash_sha512,
};

const SALT: [u8; 4] = [1, 2, 3, 4];
const PASSWORD: &str = "rust3_t0p_sEkr37";

#[test]
fn test_sha256_hash_matches_known_vector() {
    assert_eq!(
        base64_encoded_salted_password_hash_sha256(&SALT, PASSWORD),
        "AQIDBIywh1kzky+VY4R7xQZWzfCHvURJAZg1wrHCgoNNgdUA"
    );
}

#[test]
fn test_sha512_hash_matches_known_vector() {
    assert_eq!(
        base64_encoded_salted_password_hash_sha512(&SALT, PASSWORD),
        "AQIDBOHDkd0F5VNIchhktu+Lc8m7DTFp1zttMPf6S39tqNYrFnBzENPSPZjCpZdhwMsobsLgTEgrCKYHgLTEG8DzZIA="
    );
}
