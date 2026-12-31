//! Pairing-administration request builders and list-reply parse. No crypto.

use crate::error::HapError;
use crate::tlv::{tag, Tlv8};
use crate::types::{ListedPairing, Method, PairingPermission};

pub fn add_pairing_request(
    identifier: &[u8],
    public_key: [u8; 32],
    permission: PairingPermission,
) -> Tlv8 {
    let mut message = Tlv8::new();
    message.push_byte(tag::STATE, 1);
    message.push_byte(tag::METHOD, Method::AddPairing as u8);
    message.push(tag::IDENTIFIER, identifier.to_vec());
    message.push(tag::PUBLIC_KEY, public_key.to_vec());
    message.push_byte(tag::PERMISSIONS, permission.byte());
    message
}

pub fn remove_pairing_request(identifier: &[u8]) -> Tlv8 {
    let mut message = Tlv8::new();
    message.push_byte(tag::STATE, 1);
    message.push_byte(tag::METHOD, Method::RemovePairing as u8);
    message.push(tag::IDENTIFIER, identifier.to_vec());
    message
}

pub fn list_pairings_request() -> Tlv8 {
    let mut message = Tlv8::new();
    message.push_byte(tag::STATE, 1);
    message.push_byte(tag::METHOD, Method::ListPairings as u8);
    message
}

pub fn parse_listed_pairings(reply: &Tlv8) -> Result<Vec<ListedPairing>, HapError> {
    let mut pairings = Vec::new();
    let mut identifier: Option<Vec<u8>> = None;
    let mut public_key: Option<[u8; 32]> = None;
    let mut permission: Option<PairingPermission> = None;
    for (item_tag, value) in reply.iter() {
        match item_tag {
            tag::STATE => {}
            tag::IDENTIFIER => identifier = Some(value.to_vec()),
            tag::PUBLIC_KEY => {
                public_key = Some(
                    value
                        .try_into()
                        .map_err(|_| HapError::ListPublicKeyLength)?,
                );
            }
            tag::PERMISSIONS => {
                let byte = match value {
                    [single] => *single,
                    _ => return Err(HapError::ListPermissionsLength),
                };
                permission = Some(
                    PairingPermission::from_byte(byte).ok_or(HapError::ListPermissionsUnknown)?,
                );
            }
            tag::SEPARATOR => {
                pairings.push(take_listed_pairing(
                    &mut identifier,
                    &mut public_key,
                    &mut permission,
                )?);
            }
            _ => {}
        }
    }
    if identifier.is_some() || public_key.is_some() || permission.is_some() {
        pairings.push(take_listed_pairing(
            &mut identifier,
            &mut public_key,
            &mut permission,
        )?);
    }
    Ok(pairings)
}

fn take_listed_pairing(
    identifier: &mut Option<Vec<u8>>,
    public_key: &mut Option<[u8; 32]>,
    permission: &mut Option<PairingPermission>,
) -> Result<ListedPairing, HapError> {
    Ok(ListedPairing {
        identifier: identifier.take().ok_or(HapError::ListMissingIdentifier)?,
        public_key: public_key.take().ok_or(HapError::ListMissingPublicKey)?,
        permission: permission.take().ok_or(HapError::ListMissingPermissions)?,
    })
}
