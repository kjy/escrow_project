/**
 * Program IDL in camelCase format in order to be used in JS/TS.
 *
 * Note that this is only a type helper and is not the actual IDL. The original
 * IDL can be found at `target/idl/escrow_project.json`.
 */
export type EscrowProject = {
  "address": "EB6aKTSUZdmp1TJMvKgQ2UFD8YUBtJCiMZBNcNm4bvKp",
  "metadata": {
    "name": "escrowProject",
    "version": "0.1.0",
    "spec": "0.1.0",
    "description": "Created with Anchor"
  },
  "docs": [
    "The `#[program]` macro tells Anchor that this module contains",
    "the public instructions for the Solana program.",
    "",
    "These functions are the entry points that clients can call.",
    "",
    "Each function receives a `Context` containing the accounts required",
    "by that instruction. The detailed business logic is then passed to",
    "a handler in the `instructions` module."
  ],
  "instructions": [
    {
      "name": "cancel",
      "docs": [
        "Cancels an existing escrow offer.",
        "",
        "The maker's offered tokens are returned from the vault,",
        "and the vault and escrow accounts are closed."
      ],
      "discriminator": [
        232,
        219,
        223,
        41,
        219,
        236,
        220,
        190
      ],
      "accounts": [
        {
          "name": "maker",
          "docs": [
            "The wallet that originally created the escrow.",
            "Must sign the transaction."
          ],
          "writable": true,
          "signer": true,
          "relations": [
            "escrow"
          ]
        },
        {
          "name": "offeredMint",
          "docs": [
            "The SPL token mint being returned to the maker."
          ],
          "relations": [
            "escrow"
          ]
        },
        {
          "name": "escrow",
          "docs": [
            "The escrow account that stores the trade information.",
            "",
            "Anchor checks:",
            "- the maker matches",
            "- the offered mint matches",
            "- the vault matches",
            "",
            "When this instruction finishes successfully,",
            "the escrow account is automatically closed and",
            "its rent is refunded to the maker."
          ],
          "writable": true
        },
        {
          "name": "vault",
          "docs": [
            "PDA-owned token account holding the maker's deposited tokens."
          ],
          "writable": true,
          "relations": [
            "escrow"
          ]
        },
        {
          "name": "makerTokenAccount",
          "docs": [
            "The maker's Associated Token Account (ATA).",
            "",
            "Refunded tokens are deposited here."
          ],
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "account",
                "path": "maker"
              },
              {
                "kind": "const",
                "value": [
                  6,
                  221,
                  246,
                  225,
                  215,
                  101,
                  161,
                  147,
                  217,
                  203,
                  225,
                  70,
                  206,
                  235,
                  121,
                  172,
                  28,
                  180,
                  133,
                  237,
                  95,
                  91,
                  55,
                  145,
                  58,
                  140,
                  245,
                  133,
                  126,
                  255,
                  0,
                  169
                ]
              },
              {
                "kind": "account",
                "path": "offeredMint"
              }
            ],
            "program": {
              "kind": "const",
              "value": [
                140,
                151,
                37,
                143,
                78,
                36,
                137,
                241,
                187,
                61,
                16,
                41,
                20,
                142,
                13,
                131,
                11,
                90,
                19,
                153,
                218,
                255,
                16,
                132,
                4,
                142,
                123,
                216,
                219,
                233,
                248,
                89
              ]
            }
          }
        },
        {
          "name": "tokenProgram",
          "docs": [
            "SPL Token Program used to transfer and close token accounts."
          ],
          "address": "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"
        }
      ],
      "args": []
    },
    {
      "name": "make",
      "docs": [
        "Creates a new escrow offer.",
        "",
        "The maker:",
        "",
        "- creates an Escrow PDA;",
        "- creates a PDA-controlled token vault;",
        "- stores the trade terms;",
        "- deposits the offered tokens into the vault.",
        "",
        "Parameters:",
        "",
        "- `escrow_id`: unique ID used in the Escrow PDA seeds;",
        "- `offered_amount`: number of tokens placed in the vault;",
        "- `requested_amount`: number of tokens wanted in return."
      ],
      "discriminator": [
        138,
        227,
        232,
        77,
        223,
        166,
        96,
        197
      ],
      "accounts": [
        {
          "name": "maker",
          "docs": [
            "The wallet creating the escrow offer.",
            "",
            "The maker must sign the transaction because:",
            "",
            "- the maker pays to create the new accounts;",
            "- tokens are transferred out of the maker's token account."
          ],
          "writable": true,
          "signer": true
        },
        {
          "name": "escrow",
          "docs": [
            "The Escrow PDA account.",
            "",
            "This account stores the terms of the trade, including:",
            "",
            "- the maker's public key;",
            "- the offered and requested token mints;",
            "- the offered and requested amounts;",
            "- the vault address;",
            "- the PDA bump;",
            "- the escrow ID.",
            "",
            "`init` tells Anchor to create this account.",
            "",
            "`payer = maker` means the maker pays the SOL needed for",
            "account creation and rent exemption.",
            "",
            "Anchor accounts require an additional 8 bytes for the",
            "account discriminator."
          ],
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  101,
                  115,
                  99,
                  114,
                  111,
                  119
                ]
              },
              {
                "kind": "account",
                "path": "maker"
              },
              {
                "kind": "arg",
                "path": "escrowId"
              }
            ]
          }
        },
        {
          "name": "offeredMint",
          "docs": [
            "Mint address of the SPL token the maker is offering.",
            "",
            "For example, the maker may offer Token A."
          ]
        },
        {
          "name": "requestedMint",
          "docs": [
            "Mint address of the SPL token the maker wants to receive.",
            "",
            "For example, the maker may request Token B."
          ]
        },
        {
          "name": "vault",
          "docs": [
            "The vault that temporarily holds the offered tokens.",
            "",
            "This is an Associated Token Account whose authority is the",
            "Escrow PDA rather than a normal wallet.",
            "",
            "Because the Escrow PDA controls the vault, the program can later",
            "authorize a transfer during the `take` or `cancel` instruction."
          ],
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "account",
                "path": "escrow"
              },
              {
                "kind": "const",
                "value": [
                  6,
                  221,
                  246,
                  225,
                  215,
                  101,
                  161,
                  147,
                  217,
                  203,
                  225,
                  70,
                  206,
                  235,
                  121,
                  172,
                  28,
                  180,
                  133,
                  237,
                  95,
                  91,
                  55,
                  145,
                  58,
                  140,
                  245,
                  133,
                  126,
                  255,
                  0,
                  169
                ]
              },
              {
                "kind": "account",
                "path": "offeredMint"
              }
            ],
            "program": {
              "kind": "const",
              "value": [
                140,
                151,
                37,
                143,
                78,
                36,
                137,
                241,
                187,
                61,
                16,
                41,
                20,
                142,
                13,
                131,
                11,
                90,
                19,
                153,
                218,
                255,
                16,
                132,
                4,
                142,
                123,
                216,
                219,
                233,
                248,
                89
              ]
            }
          }
        },
        {
          "name": "makerTokenAccount",
          "docs": [
            "The maker's token account for the offered token.",
            "",
            "The offered tokens begin in this account and are transferred",
            "into the vault during this instruction.",
            "",
            "Anchor verifies that:",
            "",
            "- this account holds the offered token;",
            "- this account belongs to the maker.",
            "",
            "It is mutable because its token balance decreases."
          ],
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "account",
                "path": "maker"
              },
              {
                "kind": "const",
                "value": [
                  6,
                  221,
                  246,
                  225,
                  215,
                  101,
                  161,
                  147,
                  217,
                  203,
                  225,
                  70,
                  206,
                  235,
                  121,
                  172,
                  28,
                  180,
                  133,
                  237,
                  95,
                  91,
                  55,
                  145,
                  58,
                  140,
                  245,
                  133,
                  126,
                  255,
                  0,
                  169
                ]
              },
              {
                "kind": "account",
                "path": "offeredMint"
              }
            ],
            "program": {
              "kind": "const",
              "value": [
                140,
                151,
                37,
                143,
                78,
                36,
                137,
                241,
                187,
                61,
                16,
                41,
                20,
                142,
                13,
                131,
                11,
                90,
                19,
                153,
                218,
                255,
                16,
                132,
                4,
                142,
                123,
                216,
                219,
                233,
                248,
                89
              ]
            }
          }
        },
        {
          "name": "tokenProgram",
          "docs": [
            "The SPL Token Program.",
            "",
            "The escrow program calls this external program to transfer",
            "tokens from the maker's token account into the vault."
          ],
          "address": "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"
        },
        {
          "name": "associatedTokenProgram",
          "docs": [
            "The Associated Token Program.",
            "",
            "Anchor uses this program to create the vault as an",
            "Associated Token Account."
          ],
          "address": "ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL"
        },
        {
          "name": "systemProgram",
          "docs": [
            "The Solana System Program.",
            "",
            "Anchor uses this program when creating the Escrow PDA account."
          ],
          "address": "11111111111111111111111111111111"
        }
      ],
      "args": [
        {
          "name": "escrowId",
          "type": "u64"
        },
        {
          "name": "offeredAmount",
          "type": "u64"
        },
        {
          "name": "requestedAmount",
          "type": "u64"
        }
      ]
    },
    {
      "name": "take",
      "docs": [
        "Accepts an existing escrow offer.",
        "",
        "The taker sends the requested tokens to the maker.",
        "The vault then sends the offered tokens to the taker.",
        "After the exchange succeeds, the vault and escrow accounts close."
      ],
      "discriminator": [
        149,
        226,
        52,
        104,
        6,
        142,
        230,
        39
      ],
      "accounts": [
        {
          "name": "taker",
          "docs": [
            "The user accepting the escrow offer.",
            "",
            "The taker must sign because tokens will be transferred out of",
            "the taker's requested-token account.",
            "",
            "This account is mutable because it may pay transaction fees."
          ],
          "writable": true,
          "signer": true
        },
        {
          "name": "escrow",
          "docs": [
            "The Escrow PDA containing the terms of the trade.",
            "",
            "Anchor checks that:",
            "",
            "- `offered_mint` matches the mint stored in the escrow;",
            "- `requested_mint` matches the mint stored in the escrow;",
            "- `vault` matches the vault stored in the escrow.",
            "",
            "`close = maker` tells Anchor to close the escrow account after",
            "the instruction succeeds and send its remaining SOL rent to the maker."
          ],
          "writable": true
        },
        {
          "name": "maker",
          "docs": [
            "The wallet that originally created the escrow offer.",
            "",
            "The maker receives:",
            "",
            "- the requested tokens from the taker;",
            "- the SOL rent returned when the vault is closed;",
            "- the SOL rent returned when the escrow account is closed.",
            "",
            "`address = escrow.maker` verifies that this is the same maker",
            "whose public key is stored in the Escrow account."
          ],
          "writable": true
        },
        {
          "name": "offeredMint",
          "docs": [
            "Mint of the token stored in the vault.",
            "",
            "This is the token the maker is offering to the taker."
          ],
          "relations": [
            "escrow"
          ]
        },
        {
          "name": "requestedMint",
          "docs": [
            "Mint of the token the maker wants to receive.",
            "",
            "The taker must pay this type of token to accept the offer."
          ],
          "relations": [
            "escrow"
          ]
        },
        {
          "name": "vault",
          "docs": [
            "PDA-controlled token account holding the offered tokens.",
            "",
            "The Escrow PDA is the authority for this vault.",
            "",
            "It is mutable because:",
            "",
            "- its token balance will decrease;",
            "- the account will be closed after the transfer."
          ],
          "writable": true,
          "relations": [
            "escrow"
          ]
        },
        {
          "name": "takerRequestedTokenAccount",
          "docs": [
            "The taker's token account containing the requested token.",
            "",
            "This is the source account for Transfer 1:",
            "",
            "Taker → Maker",
            "",
            "Anchor verifies that:",
            "",
            "- it contains the requested token;",
            "- it belongs to the taker."
          ],
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "account",
                "path": "taker"
              },
              {
                "kind": "const",
                "value": [
                  6,
                  221,
                  246,
                  225,
                  215,
                  101,
                  161,
                  147,
                  217,
                  203,
                  225,
                  70,
                  206,
                  235,
                  121,
                  172,
                  28,
                  180,
                  133,
                  237,
                  95,
                  91,
                  55,
                  145,
                  58,
                  140,
                  245,
                  133,
                  126,
                  255,
                  0,
                  169
                ]
              },
              {
                "kind": "account",
                "path": "requestedMint"
              }
            ],
            "program": {
              "kind": "const",
              "value": [
                140,
                151,
                37,
                143,
                78,
                36,
                137,
                241,
                187,
                61,
                16,
                41,
                20,
                142,
                13,
                131,
                11,
                90,
                19,
                153,
                218,
                255,
                16,
                132,
                4,
                142,
                123,
                216,
                219,
                233,
                248,
                89
              ]
            }
          }
        },
        {
          "name": "makerRequestedTokenAccount",
          "docs": [
            "The maker's token account for the requested token.",
            "",
            "This is the destination account for Transfer 1.",
            "",
            "Anchor verifies that:",
            "",
            "- it contains the requested token;",
            "- it belongs to the maker."
          ],
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "account",
                "path": "maker"
              },
              {
                "kind": "const",
                "value": [
                  6,
                  221,
                  246,
                  225,
                  215,
                  101,
                  161,
                  147,
                  217,
                  203,
                  225,
                  70,
                  206,
                  235,
                  121,
                  172,
                  28,
                  180,
                  133,
                  237,
                  95,
                  91,
                  55,
                  145,
                  58,
                  140,
                  245,
                  133,
                  126,
                  255,
                  0,
                  169
                ]
              },
              {
                "kind": "account",
                "path": "requestedMint"
              }
            ],
            "program": {
              "kind": "const",
              "value": [
                140,
                151,
                37,
                143,
                78,
                36,
                137,
                241,
                187,
                61,
                16,
                41,
                20,
                142,
                13,
                131,
                11,
                90,
                19,
                153,
                218,
                255,
                16,
                132,
                4,
                142,
                123,
                216,
                219,
                233,
                248,
                89
              ]
            }
          }
        },
        {
          "name": "takerOfferedTokenAccount",
          "docs": [
            "The taker's token account for the offered token.",
            "",
            "This is the destination account for Transfer 2:",
            "",
            "Vault → Taker",
            "",
            "Anchor verifies that:",
            "",
            "- it contains the offered token;",
            "- it belongs to the taker."
          ],
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "account",
                "path": "taker"
              },
              {
                "kind": "const",
                "value": [
                  6,
                  221,
                  246,
                  225,
                  215,
                  101,
                  161,
                  147,
                  217,
                  203,
                  225,
                  70,
                  206,
                  235,
                  121,
                  172,
                  28,
                  180,
                  133,
                  237,
                  95,
                  91,
                  55,
                  145,
                  58,
                  140,
                  245,
                  133,
                  126,
                  255,
                  0,
                  169
                ]
              },
              {
                "kind": "account",
                "path": "offeredMint"
              }
            ],
            "program": {
              "kind": "const",
              "value": [
                140,
                151,
                37,
                143,
                78,
                36,
                137,
                241,
                187,
                61,
                16,
                41,
                20,
                142,
                13,
                131,
                11,
                90,
                19,
                153,
                218,
                255,
                16,
                132,
                4,
                142,
                123,
                216,
                219,
                233,
                248,
                89
              ]
            }
          }
        },
        {
          "name": "tokenProgram",
          "docs": [
            "The SPL Token Program.",
            "",
            "The escrow program calls this external program to:",
            "",
            "- transfer requested tokens from the taker to the maker;",
            "- transfer offered tokens from the vault to the taker;",
            "- close the vault token account."
          ],
          "address": "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"
        }
      ],
      "args": []
    }
  ],
  "accounts": [
    {
      "name": "escrow",
      "discriminator": [
        31,
        213,
        123,
        187,
        186,
        22,
        218,
        155
      ]
    }
  ],
  "errors": [
    {
      "code": 6000,
      "name": "insufficientFunds",
      "msg": "Maker does not have enough tokens to lock in escrow."
    },
    {
      "code": 6001,
      "name": "invalidMint",
      "msg": "Taker provided the wrong mint for this escrow."
    },
    {
      "code": 6002,
      "name": "invalidMaker",
      "msg": "Only the maker can cancel this escrow."
    }
  ],
  "types": [
    {
      "name": "escrow",
      "docs": [
        "Escrow PDA",
        "",
        "Stores the on-chain state for one escrow offer.",
        "",
        "Only the data that must remain on-chain after the transaction",
        "is stored here.",
        "",
        "Temporary accounts passed into instructions are NOT stored here."
      ],
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "maker",
            "docs": [
              "Wallet address of the maker.",
              "",
              "The maker is the user who created the escrow offer.",
              "",
              "This field is later used to:",
              "",
              "- verify who is allowed to cancel the escrow;",
              "- recreate the PDA signer seeds;",
              "- determine who receives rent refunds."
            ],
            "type": "pubkey"
          },
          {
            "name": "offeredMint",
            "docs": [
              "Mint of the token the maker is offering.",
              "",
              "Example:",
              "",
              "Token A"
            ],
            "type": "pubkey"
          },
          {
            "name": "requestedMint",
            "docs": [
              "Mint of the token the maker wants to receive.",
              "",
              "Example:",
              "",
              "Token B"
            ],
            "type": "pubkey"
          },
          {
            "name": "offeredAmount",
            "docs": [
              "Number of offered tokens deposited into the vault.",
              "",
              "Example:",
              "",
              "100 Token A"
            ],
            "type": "u64"
          },
          {
            "name": "requestedAmount",
            "docs": [
              "Number of requested tokens expected from the taker.",
              "",
              "Example:",
              "",
              "50 Token B"
            ],
            "type": "u64"
          },
          {
            "name": "vault",
            "docs": [
              "Address of the PDA-controlled vault token account.",
              "",
              "The vault temporarily holds the offered tokens",
              "until the escrow is completed or canceled."
            ],
            "type": "pubkey"
          },
          {
            "name": "bump",
            "docs": [
              "PDA bump value.",
              "",
              "Anchor finds this value when creating the PDA.",
              "",
              "It is stored so the program can later recreate",
              "the PDA signer during the `take` and `cancel`",
              "instructions."
            ],
            "type": "u8"
          },
          {
            "name": "escrowId",
            "docs": [
              "Unique identifier for this escrow offer.",
              "",
              "Including the escrow ID in the PDA seeds allows",
              "one wallet to create multiple escrow offers."
            ],
            "type": "u64"
          }
        ]
      }
    }
  ]
};
