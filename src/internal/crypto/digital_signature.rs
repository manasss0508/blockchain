use serde::{Deserialize, Serialize};
use k256::{
    ecdsa::{
        SigningKey,
        VerifyingKey,
    },
};
use std::convert::TryInto;
use std::io::Write;
use rand_core::OsRng;

pub struct DigitalSignature{
    private_key: SigningKey,
    public_key: VerifyingKey,
}

#[derive(Serialize,Deserialize)]
struct DigitalSignatureBytes {
    pub private_key: [u8;32],
}

impl DigitalSignature {
    // start's digital signature algo
    pub fn start() -> Self{
        // keys exists in wallet.json
        if let Some(data) = DigitalSignature::load_key() {
            //
            let private_key = SigningKey::from_slice(&data.private_key).unwrap();
            let public_key = VerifyingKey::from(&private_key);

            Self {
                private_key,
                public_key
            }

        }else {//keys does note exists in wallet.json
            // generate keys
            let (private_key,public_key) = DigitalSignature::generate_key();

            //
            let signature = Self {
                private_key,
                public_key
            };

            // save to wallet.json
            signature.save();

            signature
        }
    }

    // converting keys to binary
    fn to_bytes(&self) -> DigitalSignatureBytes {
        DigitalSignatureBytes{
            private_key: self.private_key.to_bytes().into(),
        }
    }

    // load's the keys from wallet.json
    fn load_key() -> Option<DigitalSignatureBytes>{
        let path = std::path::Path::new("./wallet/wallet.json");

        // reading wallet.json and getting signature
        let signature_string = std::fs::read_to_string(path).unwrap();

        // convert it to
        let bytes:DigitalSignatureBytes = serde_json::from_slice(signature_string.as_bytes()).unwrap();

        //
        Some(bytes)
    }

    // generate keys
    fn generate_key() -> (SigningKey,VerifyingKey){
       let mut rng = OsRng;
        let private_key = SigningKey::random(&mut rng);
        let public_key = VerifyingKey::from(&private_key);

        (private_key,public_key)
     }

    // saves keys to wallet.json
    fn save(&self){
        // converting to bytes struct
        let bytes = self.to_bytes();

        // convert to json string
        let signature_string = serde_json::to_string(&bytes).unwrap();

        // write to wallet.json
        let path = std::path::Path::new("./wallet/wallet.json"); // file path
        // opening file
        let mut file = std::fs::OpenOptions::new()
            .open(path)
            .unwrap();
        // writing file
        file.write(signature_string.as_bytes());
    }

    //
    fn sign(&self){}

    //
    fn verify(&self){}

}

/*
start() -> load_key() it will check if existing key are available if not it will return err -> then we will generate key using
generate_key() -> create instance -> save key to wallet.json  -> then we can use DigitalSignature ...

load_key() -> if key exist take the private_key hex and form SigningKey and take public_key and form Verifying_key
-> create instance ...

save



*/