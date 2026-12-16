use super::{AuctionInstructionAccounts, to_program_error};
use crate::INCINERATOR_ID;
use ambient_auction_api::{ClaimDisputeBondAccounts, ClaimDisputeBondArgs, InstructionAccounts};
use pinocchio::{account_info::AccountInfo, instruction::AccountMeta, program_error::ProgramError};

pub struct ClaimDisputeBondInstructionAccounts<'a>(ClaimDisputeBondAccounts<'a, AccountInfo>);

impl<'a> TryFrom<&'a [AccountInfo]> for ClaimDisputeBondInstructionAccounts<'a> {
    type Error = ProgramError;

    fn try_from(accounts: &'a [AccountInfo]) -> Result<Self, Self::Error> {
        let accounts = ClaimDisputeBondAccounts::try_from(accounts).map_err(to_program_error)?;
        if !accounts
            .bundle_verification_dispute
            .is_owned_by(&ambient_auction_api::ID)
        {
            return Err(ProgramError::InvalidAccountOwner);
        }
        if accounts.incinerator.key() != &INCINERATOR_ID
            || !accounts.bundle_verification_dispute.is_writable()
            || accounts
                .bond_refund_recipient
                .is_some_and(|recipient| !recipient.is_writable())
            || (accounts.bond_refund_recipient.is_none() && !accounts.incinerator.is_writable())
        {
            return Err(ProgramError::InvalidArgument);
        }
        // The program checks the destination selected by the recorded bond outcome.
        Ok(Self(accounts))
    }
}

impl<'a> AuctionInstructionAccounts<'a> for ClaimDisputeBondInstructionAccounts<'a> {
    type Inner = ClaimDisputeBondAccounts<'a, AccountInfo>;

    fn inner(&self) -> &Self::Inner {
        &self.0
    }

    fn to_account_metas(&'a self) -> impl Iterator<Item = AccountMeta<'a>> {
        self.inner().iter().map(AccountMeta::from)
    }
}

pub struct ClaimDisputeBondInstruction<'a> {
    pub accounts: ClaimDisputeBondInstructionAccounts<'a>,
    pub data: ClaimDisputeBondArgs,
}

impl<'a> TryFrom<(&'a [AccountInfo], &'a [u8])> for ClaimDisputeBondInstruction<'a> {
    type Error = ProgramError;

    fn try_from((accounts, data): (&'a [AccountInfo], &'a [u8])) -> Result<Self, Self::Error> {
        Ok(Self {
            accounts: accounts.try_into()?,
            data: data
                .try_into()
                .map_err(|_| ProgramError::InvalidInstructionData)?,
        })
    }
}
