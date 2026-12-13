// Generated from build/proleap-grammars/src/main/antlr4/io/proleap/cobol/CobolPreprocessor.g4 by ANTLR 4.13.2
#![allow(dead_code)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(nonstandard_style)]
#![allow(unused_imports)]
#![allow(unused_mut)]
#![allow(unused_braces)]
#![allow(unused_parens)]
use antlr4rust::PredictionContextCache;
use antlr4rust::parser::{Parser, BaseParser, ParserRecog, ParserNodeType};
use antlr4rust::token_stream::TokenStream;
use antlr4rust::TokenSource;
use antlr4rust::parser_atn_simulator::ParserATNSimulator;
use antlr4rust::errors::*;
use antlr4rust::rule_context::{BaseRuleContext, CustomRuleContext, RuleContext};
use antlr4rust::recognizer::{Recognizer,Actions};
use antlr4rust::atn_deserializer::ATNDeserializer;
use antlr4rust::dfa::DFA;
use antlr4rust::atn::{ATN, INVALID_ALT};
use antlr4rust::error_strategy::{ErrorStrategy, DefaultErrorStrategy};
use antlr4rust::parser_rule_context::{BaseParserRuleContext, ParserRuleContext,cast,cast_mut};
use antlr4rust::tree::*;
use antlr4rust::token::{TOKEN_EOF,OwningToken,Token};
use antlr4rust::int_stream::EOF;
use antlr4rust::vocabulary::{Vocabulary,VocabularyImpl};
use antlr4rust::token_factory::{CommonTokenFactory,TokenFactory, TokenAware};
use super::cobolpreprocessorlistener::*;
use antlr4rust::lazy_static;
use antlr4rust::{TidAble,TidExt};

use std::marker::PhantomData;
use std::sync::Arc;
use std::rc::Rc;
use std::convert::TryFrom;
use std::cell::RefCell;
use std::ops::{DerefMut, Deref};
use std::borrow::{Borrow,BorrowMut};
use std::any::{Any,TypeId};

const _: () = {
    assert!(
        antlr4rust::const_check::version("0", "6"),
        "Incompatible version: either switch to v0.6 or regenerate with this version"
    );
};

		pub const CobolPreprocessor_ADATA:i32=1; 
		pub const CobolPreprocessor_ADV:i32=2; 
		pub const CobolPreprocessor_ALIAS:i32=3; 
		pub const CobolPreprocessor_ANSI:i32=4; 
		pub const CobolPreprocessor_ANY:i32=5; 
		pub const CobolPreprocessor_APOST:i32=6; 
		pub const CobolPreprocessor_AR:i32=7; 
		pub const CobolPreprocessor_ARITH:i32=8; 
		pub const CobolPreprocessor_AUTO:i32=9; 
		pub const CobolPreprocessor_AWO:i32=10; 
		pub const CobolPreprocessor_BIN:i32=11; 
		pub const CobolPreprocessor_BLOCK0:i32=12; 
		pub const CobolPreprocessor_BUF:i32=13; 
		pub const CobolPreprocessor_BUFSIZE:i32=14; 
		pub const CobolPreprocessor_BY:i32=15; 
		pub const CobolPreprocessor_CBL:i32=16; 
		pub const CobolPreprocessor_CBLCARD:i32=17; 
		pub const CobolPreprocessor_CICS:i32=18; 
		pub const CobolPreprocessor_CO:i32=19; 
		pub const CobolPreprocessor_COBOL2:i32=20; 
		pub const CobolPreprocessor_COBOL3:i32=21; 
		pub const CobolPreprocessor_CODEPAGE:i32=22; 
		pub const CobolPreprocessor_COMPAT:i32=23; 
		pub const CobolPreprocessor_COMPILE:i32=24; 
		pub const CobolPreprocessor_COPY:i32=25; 
		pub const CobolPreprocessor_CP:i32=26; 
		pub const CobolPreprocessor_CPP:i32=27; 
		pub const CobolPreprocessor_CPSM:i32=28; 
		pub const CobolPreprocessor_CS:i32=29; 
		pub const CobolPreprocessor_CURR:i32=30; 
		pub const CobolPreprocessor_CURRENCY:i32=31; 
		pub const CobolPreprocessor_DATA:i32=32; 
		pub const CobolPreprocessor_DATEPROC:i32=33; 
		pub const CobolPreprocessor_DBCS:i32=34; 
		pub const CobolPreprocessor_DD:i32=35; 
		pub const CobolPreprocessor_DEBUG:i32=36; 
		pub const CobolPreprocessor_DECK:i32=37; 
		pub const CobolPreprocessor_DIAGTRUNC:i32=38; 
		pub const CobolPreprocessor_DLI:i32=39; 
		pub const CobolPreprocessor_DLL:i32=40; 
		pub const CobolPreprocessor_DP:i32=41; 
		pub const CobolPreprocessor_DTR:i32=42; 
		pub const CobolPreprocessor_DU:i32=43; 
		pub const CobolPreprocessor_DUMP:i32=44; 
		pub const CobolPreprocessor_DYN:i32=45; 
		pub const CobolPreprocessor_DYNAM:i32=46; 
		pub const CobolPreprocessor_EDF:i32=47; 
		pub const CobolPreprocessor_EJECT:i32=48; 
		pub const CobolPreprocessor_EJPD:i32=49; 
		pub const CobolPreprocessor_EN:i32=50; 
		pub const CobolPreprocessor_ENGLISH:i32=51; 
		pub const CobolPreprocessor_END_EXEC:i32=52; 
		pub const CobolPreprocessor_EPILOG:i32=53; 
		pub const CobolPreprocessor_EXCI:i32=54; 
		pub const CobolPreprocessor_EXEC:i32=55; 
		pub const CobolPreprocessor_EXIT:i32=56; 
		pub const CobolPreprocessor_EXP:i32=57; 
		pub const CobolPreprocessor_EXPORTALL:i32=58; 
		pub const CobolPreprocessor_EXTEND:i32=59; 
		pub const CobolPreprocessor_FASTSRT:i32=60; 
		pub const CobolPreprocessor_FEPI:i32=61; 
		pub const CobolPreprocessor_FLAG:i32=62; 
		pub const CobolPreprocessor_FLAGSTD:i32=63; 
		pub const CobolPreprocessor_FSRT:i32=64; 
		pub const CobolPreprocessor_FULL:i32=65; 
		pub const CobolPreprocessor_GDS:i32=66; 
		pub const CobolPreprocessor_GRAPHIC:i32=67; 
		pub const CobolPreprocessor_HOOK:i32=68; 
		pub const CobolPreprocessor_IN:i32=69; 
		pub const CobolPreprocessor_INTDATE:i32=70; 
		pub const CobolPreprocessor_JA:i32=71; 
		pub const CobolPreprocessor_JP:i32=72; 
		pub const CobolPreprocessor_KA:i32=73; 
		pub const CobolPreprocessor_LANG:i32=74; 
		pub const CobolPreprocessor_LANGUAGE:i32=75; 
		pub const CobolPreprocessor_LC:i32=76; 
		pub const CobolPreprocessor_LEASM:i32=77; 
		pub const CobolPreprocessor_LENGTH:i32=78; 
		pub const CobolPreprocessor_LIB:i32=79; 
		pub const CobolPreprocessor_LILIAN:i32=80; 
		pub const CobolPreprocessor_LIN:i32=81; 
		pub const CobolPreprocessor_LINECOUNT:i32=82; 
		pub const CobolPreprocessor_LINKAGE:i32=83; 
		pub const CobolPreprocessor_LIST:i32=84; 
		pub const CobolPreprocessor_LM:i32=85; 
		pub const CobolPreprocessor_LONGMIXED:i32=86; 
		pub const CobolPreprocessor_LONGUPPER:i32=87; 
		pub const CobolPreprocessor_LPARENCHAR:i32=88; 
		pub const CobolPreprocessor_LU:i32=89; 
		pub const CobolPreprocessor_MAP:i32=90; 
		pub const CobolPreprocessor_MARGINS:i32=91; 
		pub const CobolPreprocessor_MAX:i32=92; 
		pub const CobolPreprocessor_MD:i32=93; 
		pub const CobolPreprocessor_MDECK:i32=94; 
		pub const CobolPreprocessor_MIG:i32=95; 
		pub const CobolPreprocessor_MIXED:i32=96; 
		pub const CobolPreprocessor_NAME:i32=97; 
		pub const CobolPreprocessor_NAT:i32=98; 
		pub const CobolPreprocessor_NATIONAL:i32=99; 
		pub const CobolPreprocessor_NATLANG:i32=100; 
		pub const CobolPreprocessor_NN:i32=101; 
		pub const CobolPreprocessor_NO:i32=102; 
		pub const CobolPreprocessor_NOADATA:i32=103; 
		pub const CobolPreprocessor_NOADV:i32=104; 
		pub const CobolPreprocessor_NOALIAS:i32=105; 
		pub const CobolPreprocessor_NOAWO:i32=106; 
		pub const CobolPreprocessor_NOBLOCK0:i32=107; 
		pub const CobolPreprocessor_NOC:i32=108; 
		pub const CobolPreprocessor_NOCBLCARD:i32=109; 
		pub const CobolPreprocessor_NOCICS:i32=110; 
		pub const CobolPreprocessor_NOCMPR2:i32=111; 
		pub const CobolPreprocessor_NOCOMPILE:i32=112; 
		pub const CobolPreprocessor_NOCPSM:i32=113; 
		pub const CobolPreprocessor_NOCURR:i32=114; 
		pub const CobolPreprocessor_NOCURRENCY:i32=115; 
		pub const CobolPreprocessor_NOD:i32=116; 
		pub const CobolPreprocessor_NODATEPROC:i32=117; 
		pub const CobolPreprocessor_NODBCS:i32=118; 
		pub const CobolPreprocessor_NODE:i32=119; 
		pub const CobolPreprocessor_NODEBUG:i32=120; 
		pub const CobolPreprocessor_NODECK:i32=121; 
		pub const CobolPreprocessor_NODIAGTRUNC:i32=122; 
		pub const CobolPreprocessor_NODLL:i32=123; 
		pub const CobolPreprocessor_NODU:i32=124; 
		pub const CobolPreprocessor_NODUMP:i32=125; 
		pub const CobolPreprocessor_NODP:i32=126; 
		pub const CobolPreprocessor_NODTR:i32=127; 
		pub const CobolPreprocessor_NODYN:i32=128; 
		pub const CobolPreprocessor_NODYNAM:i32=129; 
		pub const CobolPreprocessor_NOEDF:i32=130; 
		pub const CobolPreprocessor_NOEJPD:i32=131; 
		pub const CobolPreprocessor_NOEPILOG:i32=132; 
		pub const CobolPreprocessor_NOEXIT:i32=133; 
		pub const CobolPreprocessor_NOEXP:i32=134; 
		pub const CobolPreprocessor_NOEXPORTALL:i32=135; 
		pub const CobolPreprocessor_NOF:i32=136; 
		pub const CobolPreprocessor_NOFASTSRT:i32=137; 
		pub const CobolPreprocessor_NOFEPI:i32=138; 
		pub const CobolPreprocessor_NOFLAG:i32=139; 
		pub const CobolPreprocessor_NOFLAGMIG:i32=140; 
		pub const CobolPreprocessor_NOFLAGSTD:i32=141; 
		pub const CobolPreprocessor_NOFSRT:i32=142; 
		pub const CobolPreprocessor_NOGRAPHIC:i32=143; 
		pub const CobolPreprocessor_NOHOOK:i32=144; 
		pub const CobolPreprocessor_NOLENGTH:i32=145; 
		pub const CobolPreprocessor_NOLIB:i32=146; 
		pub const CobolPreprocessor_NOLINKAGE:i32=147; 
		pub const CobolPreprocessor_NOLIST:i32=148; 
		pub const CobolPreprocessor_NOMAP:i32=149; 
		pub const CobolPreprocessor_NOMD:i32=150; 
		pub const CobolPreprocessor_NOMDECK:i32=151; 
		pub const CobolPreprocessor_NONAME:i32=152; 
		pub const CobolPreprocessor_NONUM:i32=153; 
		pub const CobolPreprocessor_NONUMBER:i32=154; 
		pub const CobolPreprocessor_NOOBJ:i32=155; 
		pub const CobolPreprocessor_NOOBJECT:i32=156; 
		pub const CobolPreprocessor_NOOFF:i32=157; 
		pub const CobolPreprocessor_NOOFFSET:i32=158; 
		pub const CobolPreprocessor_NOOPSEQUENCE:i32=159; 
		pub const CobolPreprocessor_NOOPT:i32=160; 
		pub const CobolPreprocessor_NOOPTIMIZE:i32=161; 
		pub const CobolPreprocessor_NOOPTIONS:i32=162; 
		pub const CobolPreprocessor_NOP:i32=163; 
		pub const CobolPreprocessor_NOPFD:i32=164; 
		pub const CobolPreprocessor_NOPROLOG:i32=165; 
		pub const CobolPreprocessor_NORENT:i32=166; 
		pub const CobolPreprocessor_NOS:i32=167; 
		pub const CobolPreprocessor_NOSEP:i32=168; 
		pub const CobolPreprocessor_NOSEPARATE:i32=169; 
		pub const CobolPreprocessor_NOSEQ:i32=170; 
		pub const CobolPreprocessor_NOSOURCE:i32=171; 
		pub const CobolPreprocessor_NOSPIE:i32=172; 
		pub const CobolPreprocessor_NOSQL:i32=173; 
		pub const CobolPreprocessor_NOSQLC:i32=174; 
		pub const CobolPreprocessor_NOSQLCCSID:i32=175; 
		pub const CobolPreprocessor_NOSSR:i32=176; 
		pub const CobolPreprocessor_NOSSRANGE:i32=177; 
		pub const CobolPreprocessor_NOSTDTRUNC:i32=178; 
		pub const CobolPreprocessor_NOSEQUENCE:i32=179; 
		pub const CobolPreprocessor_NOTERM:i32=180; 
		pub const CobolPreprocessor_NOTERMINAL:i32=181; 
		pub const CobolPreprocessor_NOTEST:i32=182; 
		pub const CobolPreprocessor_NOTHREAD:i32=183; 
		pub const CobolPreprocessor_NOTRIG:i32=184; 
		pub const CobolPreprocessor_NOVBREF:i32=185; 
		pub const CobolPreprocessor_NOWD:i32=186; 
		pub const CobolPreprocessor_NOWORD:i32=187; 
		pub const CobolPreprocessor_NOX:i32=188; 
		pub const CobolPreprocessor_NOXREF:i32=189; 
		pub const CobolPreprocessor_NOZWB:i32=190; 
		pub const CobolPreprocessor_NS:i32=191; 
		pub const CobolPreprocessor_NSEQ:i32=192; 
		pub const CobolPreprocessor_NSYMBOL:i32=193; 
		pub const CobolPreprocessor_NUM:i32=194; 
		pub const CobolPreprocessor_NUMBER:i32=195; 
		pub const CobolPreprocessor_NUMPROC:i32=196; 
		pub const CobolPreprocessor_OBJ:i32=197; 
		pub const CobolPreprocessor_OBJECT:i32=198; 
		pub const CobolPreprocessor_OF:i32=199; 
		pub const CobolPreprocessor_OFF:i32=200; 
		pub const CobolPreprocessor_OFFSET:i32=201; 
		pub const CobolPreprocessor_ON:i32=202; 
		pub const CobolPreprocessor_OP:i32=203; 
		pub const CobolPreprocessor_OPMARGINS:i32=204; 
		pub const CobolPreprocessor_OPSEQUENCE:i32=205; 
		pub const CobolPreprocessor_OPT:i32=206; 
		pub const CobolPreprocessor_OPTFILE:i32=207; 
		pub const CobolPreprocessor_OPTIMIZE:i32=208; 
		pub const CobolPreprocessor_OPTIONS:i32=209; 
		pub const CobolPreprocessor_OUT:i32=210; 
		pub const CobolPreprocessor_OUTDD:i32=211; 
		pub const CobolPreprocessor_PFD:i32=212; 
		pub const CobolPreprocessor_PPTDBG:i32=213; 
		pub const CobolPreprocessor_PGMN:i32=214; 
		pub const CobolPreprocessor_PGMNAME:i32=215; 
		pub const CobolPreprocessor_PROCESS:i32=216; 
		pub const CobolPreprocessor_PROLOG:i32=217; 
		pub const CobolPreprocessor_QUOTE:i32=218; 
		pub const CobolPreprocessor_RENT:i32=219; 
		pub const CobolPreprocessor_REPLACE:i32=220; 
		pub const CobolPreprocessor_REPLACING:i32=221; 
		pub const CobolPreprocessor_RMODE:i32=222; 
		pub const CobolPreprocessor_RPARENCHAR:i32=223; 
		pub const CobolPreprocessor_SEP:i32=224; 
		pub const CobolPreprocessor_SEPARATE:i32=225; 
		pub const CobolPreprocessor_SEQ:i32=226; 
		pub const CobolPreprocessor_SEQUENCE:i32=227; 
		pub const CobolPreprocessor_SHORT:i32=228; 
		pub const CobolPreprocessor_SIZE:i32=229; 
		pub const CobolPreprocessor_SOURCE:i32=230; 
		pub const CobolPreprocessor_SP:i32=231; 
		pub const CobolPreprocessor_SPACE:i32=232; 
		pub const CobolPreprocessor_SPIE:i32=233; 
		pub const CobolPreprocessor_SQL:i32=234; 
		pub const CobolPreprocessor_SQLC:i32=235; 
		pub const CobolPreprocessor_SQLCCSID:i32=236; 
		pub const CobolPreprocessor_SQLIMS:i32=237; 
		pub const CobolPreprocessor_SKIP1:i32=238; 
		pub const CobolPreprocessor_SKIP2:i32=239; 
		pub const CobolPreprocessor_SKIP3:i32=240; 
		pub const CobolPreprocessor_SS:i32=241; 
		pub const CobolPreprocessor_SSR:i32=242; 
		pub const CobolPreprocessor_SSRANGE:i32=243; 
		pub const CobolPreprocessor_STD:i32=244; 
		pub const CobolPreprocessor_SUPPRESS:i32=245; 
		pub const CobolPreprocessor_SYSEIB:i32=246; 
		pub const CobolPreprocessor_SZ:i32=247; 
		pub const CobolPreprocessor_TERM:i32=248; 
		pub const CobolPreprocessor_TERMINAL:i32=249; 
		pub const CobolPreprocessor_TEST:i32=250; 
		pub const CobolPreprocessor_THREAD:i32=251; 
		pub const CobolPreprocessor_TITLE:i32=252; 
		pub const CobolPreprocessor_TRIG:i32=253; 
		pub const CobolPreprocessor_TRUNC:i32=254; 
		pub const CobolPreprocessor_UE:i32=255; 
		pub const CobolPreprocessor_UPPER:i32=256; 
		pub const CobolPreprocessor_VBREF:i32=257; 
		pub const CobolPreprocessor_WD:i32=258; 
		pub const CobolPreprocessor_WORD:i32=259; 
		pub const CobolPreprocessor_XMLPARSE:i32=260; 
		pub const CobolPreprocessor_XMLSS:i32=261; 
		pub const CobolPreprocessor_XOPTS:i32=262; 
		pub const CobolPreprocessor_XP:i32=263; 
		pub const CobolPreprocessor_XREF:i32=264; 
		pub const CobolPreprocessor_YEARWINDOW:i32=265; 
		pub const CobolPreprocessor_YW:i32=266; 
		pub const CobolPreprocessor_ZWB:i32=267; 
		pub const CobolPreprocessor_C_CHAR:i32=268; 
		pub const CobolPreprocessor_D_CHAR:i32=269; 
		pub const CobolPreprocessor_E_CHAR:i32=270; 
		pub const CobolPreprocessor_F_CHAR:i32=271; 
		pub const CobolPreprocessor_H_CHAR:i32=272; 
		pub const CobolPreprocessor_I_CHAR:i32=273; 
		pub const CobolPreprocessor_M_CHAR:i32=274; 
		pub const CobolPreprocessor_N_CHAR:i32=275; 
		pub const CobolPreprocessor_Q_CHAR:i32=276; 
		pub const CobolPreprocessor_S_CHAR:i32=277; 
		pub const CobolPreprocessor_U_CHAR:i32=278; 
		pub const CobolPreprocessor_W_CHAR:i32=279; 
		pub const CobolPreprocessor_X_CHAR:i32=280; 
		pub const CobolPreprocessor_COMMENTTAG:i32=281; 
		pub const CobolPreprocessor_COMMACHAR:i32=282; 
		pub const CobolPreprocessor_DOT:i32=283; 
		pub const CobolPreprocessor_DOUBLEEQUALCHAR:i32=284; 
		pub const CobolPreprocessor_NONNUMERICLITERAL:i32=285; 
		pub const CobolPreprocessor_NUMERICLITERAL:i32=286; 
		pub const CobolPreprocessor_IDENTIFIER:i32=287; 
		pub const CobolPreprocessor_FILENAME:i32=288; 
		pub const CobolPreprocessor_NEWLINE:i32=289; 
		pub const CobolPreprocessor_COMMENTLINE:i32=290; 
		pub const CobolPreprocessor_WS:i32=291; 
		pub const CobolPreprocessor_TEXT:i32=292;
	pub const CobolPreprocessor_EOF:i32=EOF;
	pub const RULE_startRule:usize = 0; 
	pub const RULE_compilerOptions:usize = 1; 
	pub const RULE_compilerXOpts:usize = 2; 
	pub const RULE_compilerOption:usize = 3; 
	pub const RULE_execCicsStatement:usize = 4; 
	pub const RULE_execSqlStatement:usize = 5; 
	pub const RULE_execSqlImsStatement:usize = 6; 
	pub const RULE_copyStatement:usize = 7; 
	pub const RULE_copySource:usize = 8; 
	pub const RULE_copyLibrary:usize = 9; 
	pub const RULE_replacingPhrase:usize = 10; 
	pub const RULE_replaceArea:usize = 11; 
	pub const RULE_replaceByStatement:usize = 12; 
	pub const RULE_replaceOffStatement:usize = 13; 
	pub const RULE_replaceClause:usize = 14; 
	pub const RULE_directoryPhrase:usize = 15; 
	pub const RULE_familyPhrase:usize = 16; 
	pub const RULE_replaceable:usize = 17; 
	pub const RULE_replacement:usize = 18; 
	pub const RULE_ejectStatement:usize = 19; 
	pub const RULE_skipStatement:usize = 20; 
	pub const RULE_titleStatement:usize = 21; 
	pub const RULE_pseudoText:usize = 22; 
	pub const RULE_charData:usize = 23; 
	pub const RULE_charDataSql:usize = 24; 
	pub const RULE_charDataLine:usize = 25; 
	pub const RULE_cobolWord:usize = 26; 
	pub const RULE_literal:usize = 27; 
	pub const RULE_filename:usize = 28; 
	pub const RULE_charDataKeyword:usize = 29;
	pub const ruleNames: [&'static str; 30] =  [
		"startRule", "compilerOptions", "compilerXOpts", "compilerOption", "execCicsStatement", 
		"execSqlStatement", "execSqlImsStatement", "copyStatement", "copySource", 
		"copyLibrary", "replacingPhrase", "replaceArea", "replaceByStatement", 
		"replaceOffStatement", "replaceClause", "directoryPhrase", "familyPhrase", 
		"replaceable", "replacement", "ejectStatement", "skipStatement", "titleStatement", 
		"pseudoText", "charData", "charDataSql", "charDataLine", "cobolWord", 
		"literal", "filename", "charDataKeyword"
	];


	pub const _LITERAL_NAMES: [Option<&'static str>;285] = [
		None, None, None, None, None, None, None, None, None, None, None, None, 
		None, None, None, None, None, None, None, None, None, None, None, None, 
		None, None, None, None, None, None, None, None, None, None, None, None, 
		None, None, None, None, None, None, None, None, None, None, None, None, 
		None, None, None, None, None, None, None, None, None, None, None, None, 
		None, None, None, None, None, None, None, None, None, None, None, None, 
		None, None, None, None, None, None, None, None, None, None, None, None, 
		None, None, None, None, Some("'('"), None, None, None, None, None, None, 
		None, None, None, None, None, None, None, None, None, None, None, None, 
		None, None, None, None, None, None, None, None, None, None, None, None, 
		None, None, None, None, None, None, None, None, None, None, None, None, 
		None, None, None, None, None, None, None, None, None, None, None, None, 
		None, None, None, None, None, None, None, None, None, None, None, None, 
		None, None, None, None, None, None, None, None, None, None, None, None, 
		None, None, None, None, None, None, None, None, None, None, None, None, 
		None, None, None, None, None, None, None, None, None, None, None, None, 
		None, None, None, None, None, None, None, None, None, None, None, None, 
		None, None, None, None, None, None, None, None, None, None, None, None, 
		None, None, None, None, None, None, None, None, Some("')'"), None, None, 
		None, None, None, None, None, None, None, None, None, None, None, None, 
		None, None, None, None, None, None, None, None, None, None, None, None, 
		None, None, None, None, None, None, None, None, None, None, None, None, 
		None, None, None, None, None, None, None, None, None, None, None, None, 
		None, None, None, None, None, None, None, Some("'*>'"), Some("','"), Some("'.'"), 
		Some("'=='")
	];
	pub const _SYMBOLIC_NAMES: [Option<&'static str>;293]  = [
		None, Some("ADATA"), Some("ADV"), Some("ALIAS"), Some("ANSI"), Some("ANY"), 
		Some("APOST"), Some("AR"), Some("ARITH"), Some("AUTO"), Some("AWO"), Some("BIN"), 
		Some("BLOCK0"), Some("BUF"), Some("BUFSIZE"), Some("BY"), Some("CBL"), 
		Some("CBLCARD"), Some("CICS"), Some("CO"), Some("COBOL2"), Some("COBOL3"), 
		Some("CODEPAGE"), Some("COMPAT"), Some("COMPILE"), Some("COPY"), Some("CP"), 
		Some("CPP"), Some("CPSM"), Some("CS"), Some("CURR"), Some("CURRENCY"), 
		Some("DATA"), Some("DATEPROC"), Some("DBCS"), Some("DD"), Some("DEBUG"), 
		Some("DECK"), Some("DIAGTRUNC"), Some("DLI"), Some("DLL"), Some("DP"), 
		Some("DTR"), Some("DU"), Some("DUMP"), Some("DYN"), Some("DYNAM"), Some("EDF"), 
		Some("EJECT"), Some("EJPD"), Some("EN"), Some("ENGLISH"), Some("END_EXEC"), 
		Some("EPILOG"), Some("EXCI"), Some("EXEC"), Some("EXIT"), Some("EXP"), 
		Some("EXPORTALL"), Some("EXTEND"), Some("FASTSRT"), Some("FEPI"), Some("FLAG"), 
		Some("FLAGSTD"), Some("FSRT"), Some("FULL"), Some("GDS"), Some("GRAPHIC"), 
		Some("HOOK"), Some("IN"), Some("INTDATE"), Some("JA"), Some("JP"), Some("KA"), 
		Some("LANG"), Some("LANGUAGE"), Some("LC"), Some("LEASM"), Some("LENGTH"), 
		Some("LIB"), Some("LILIAN"), Some("LIN"), Some("LINECOUNT"), Some("LINKAGE"), 
		Some("LIST"), Some("LM"), Some("LONGMIXED"), Some("LONGUPPER"), Some("LPARENCHAR"), 
		Some("LU"), Some("MAP"), Some("MARGINS"), Some("MAX"), Some("MD"), Some("MDECK"), 
		Some("MIG"), Some("MIXED"), Some("NAME"), Some("NAT"), Some("NATIONAL"), 
		Some("NATLANG"), Some("NN"), Some("NO"), Some("NOADATA"), Some("NOADV"), 
		Some("NOALIAS"), Some("NOAWO"), Some("NOBLOCK0"), Some("NOC"), Some("NOCBLCARD"), 
		Some("NOCICS"), Some("NOCMPR2"), Some("NOCOMPILE"), Some("NOCPSM"), Some("NOCURR"), 
		Some("NOCURRENCY"), Some("NOD"), Some("NODATEPROC"), Some("NODBCS"), Some("NODE"), 
		Some("NODEBUG"), Some("NODECK"), Some("NODIAGTRUNC"), Some("NODLL"), Some("NODU"), 
		Some("NODUMP"), Some("NODP"), Some("NODTR"), Some("NODYN"), Some("NODYNAM"), 
		Some("NOEDF"), Some("NOEJPD"), Some("NOEPILOG"), Some("NOEXIT"), Some("NOEXP"), 
		Some("NOEXPORTALL"), Some("NOF"), Some("NOFASTSRT"), Some("NOFEPI"), Some("NOFLAG"), 
		Some("NOFLAGMIG"), Some("NOFLAGSTD"), Some("NOFSRT"), Some("NOGRAPHIC"), 
		Some("NOHOOK"), Some("NOLENGTH"), Some("NOLIB"), Some("NOLINKAGE"), Some("NOLIST"), 
		Some("NOMAP"), Some("NOMD"), Some("NOMDECK"), Some("NONAME"), Some("NONUM"), 
		Some("NONUMBER"), Some("NOOBJ"), Some("NOOBJECT"), Some("NOOFF"), Some("NOOFFSET"), 
		Some("NOOPSEQUENCE"), Some("NOOPT"), Some("NOOPTIMIZE"), Some("NOOPTIONS"), 
		Some("NOP"), Some("NOPFD"), Some("NOPROLOG"), Some("NORENT"), Some("NOS"), 
		Some("NOSEP"), Some("NOSEPARATE"), Some("NOSEQ"), Some("NOSOURCE"), Some("NOSPIE"), 
		Some("NOSQL"), Some("NOSQLC"), Some("NOSQLCCSID"), Some("NOSSR"), Some("NOSSRANGE"), 
		Some("NOSTDTRUNC"), Some("NOSEQUENCE"), Some("NOTERM"), Some("NOTERMINAL"), 
		Some("NOTEST"), Some("NOTHREAD"), Some("NOTRIG"), Some("NOVBREF"), Some("NOWD"), 
		Some("NOWORD"), Some("NOX"), Some("NOXREF"), Some("NOZWB"), Some("NS"), 
		Some("NSEQ"), Some("NSYMBOL"), Some("NUM"), Some("NUMBER"), Some("NUMPROC"), 
		Some("OBJ"), Some("OBJECT"), Some("OF"), Some("OFF"), Some("OFFSET"), 
		Some("ON"), Some("OP"), Some("OPMARGINS"), Some("OPSEQUENCE"), Some("OPT"), 
		Some("OPTFILE"), Some("OPTIMIZE"), Some("OPTIONS"), Some("OUT"), Some("OUTDD"), 
		Some("PFD"), Some("PPTDBG"), Some("PGMN"), Some("PGMNAME"), Some("PROCESS"), 
		Some("PROLOG"), Some("QUOTE"), Some("RENT"), Some("REPLACE"), Some("REPLACING"), 
		Some("RMODE"), Some("RPARENCHAR"), Some("SEP"), Some("SEPARATE"), Some("SEQ"), 
		Some("SEQUENCE"), Some("SHORT"), Some("SIZE"), Some("SOURCE"), Some("SP"), 
		Some("SPACE"), Some("SPIE"), Some("SQL"), Some("SQLC"), Some("SQLCCSID"), 
		Some("SQLIMS"), Some("SKIP1"), Some("SKIP2"), Some("SKIP3"), Some("SS"), 
		Some("SSR"), Some("SSRANGE"), Some("STD"), Some("SUPPRESS"), Some("SYSEIB"), 
		Some("SZ"), Some("TERM"), Some("TERMINAL"), Some("TEST"), Some("THREAD"), 
		Some("TITLE"), Some("TRIG"), Some("TRUNC"), Some("UE"), Some("UPPER"), 
		Some("VBREF"), Some("WD"), Some("WORD"), Some("XMLPARSE"), Some("XMLSS"), 
		Some("XOPTS"), Some("XP"), Some("XREF"), Some("YEARWINDOW"), Some("YW"), 
		Some("ZWB"), Some("C_CHAR"), Some("D_CHAR"), Some("E_CHAR"), Some("F_CHAR"), 
		Some("H_CHAR"), Some("I_CHAR"), Some("M_CHAR"), Some("N_CHAR"), Some("Q_CHAR"), 
		Some("S_CHAR"), Some("U_CHAR"), Some("W_CHAR"), Some("X_CHAR"), Some("COMMENTTAG"), 
		Some("COMMACHAR"), Some("DOT"), Some("DOUBLEEQUALCHAR"), Some("NONNUMERICLITERAL"), 
		Some("NUMERICLITERAL"), Some("IDENTIFIER"), Some("FILENAME"), Some("NEWLINE"), 
		Some("COMMENTLINE"), Some("WS"), Some("TEXT")
	];
	lazy_static!{
	    static ref _shared_context_cache: Arc<PredictionContextCache> = Arc::new(PredictionContextCache::new());
		static ref VOCABULARY: Box<dyn Vocabulary> = Box::new(VocabularyImpl::new(_LITERAL_NAMES.iter(), _SYMBOLIC_NAMES.iter(), None));
	}


type BaseParserType<'input, I> =
	BaseParser<'input,CobolPreprocessorParserExt<'input>, I, CobolPreprocessorParserContextType , dyn CobolPreprocessorListener<'input> + 'input >;

type TokenType<'input> = <LocalTokenFactory<'input> as TokenFactory<'input>>::Tok;
pub type LocalTokenFactory<'input> = CommonTokenFactory;

pub type CobolPreprocessorTreeWalker<'input,'a> =
	ParseTreeWalker<'input, 'a, CobolPreprocessorParserContextType , dyn CobolPreprocessorListener<'input> + 'a>;

/// Parser for CobolPreprocessor grammar
pub struct CobolPreprocessorParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	base:BaseParserType<'input,I>,
	interpreter:Rc<ParserATNSimulator>,
	_shared_context_cache: Box<PredictionContextCache>,
    pub err_handler: Box<dyn ErrorStrategy<'input,BaseParserType<'input,I> > >,
}

impl<'input, I> CobolPreprocessorParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
    pub fn set_error_strategy(&mut self, strategy: Box<dyn ErrorStrategy<'input,BaseParserType<'input,I> > >) {
        self.err_handler = strategy
    }

    pub fn with_strategy(input: I, strategy: Box<dyn ErrorStrategy<'input,BaseParserType<'input,I> > >) -> Self {
		let interpreter = Rc::new(ParserATNSimulator::new(
			_ATN.clone(),
			_decision_to_DFA.clone(),
			_shared_context_cache.clone(),
		));
		Self {
			base: BaseParser::new_base_parser(
				input,
				Rc::clone(&interpreter),
				CobolPreprocessorParserExt{
					_pd: Default::default(),
				}
			),
			interpreter,
            _shared_context_cache: Box::new(PredictionContextCache::new()),
            err_handler: strategy,
        }
    }

}

type DynStrategy<'input,I> = Box<dyn ErrorStrategy<'input,BaseParserType<'input,I>> + 'input>;

impl<'input, I> CobolPreprocessorParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
    pub fn with_dyn_strategy(input: I) -> Self{
    	Self::with_strategy(input,Box::new(DefaultErrorStrategy::new()))
    }
}

impl<'input, I> CobolPreprocessorParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
    pub fn new(input: I) -> Self{
    	Self::with_strategy(input,Box::new(DefaultErrorStrategy::new()))
    }
}

/// Trait for monomorphized trait object that corresponds to the nodes of parse tree generated for CobolPreprocessorParser
pub trait CobolPreprocessorParserContext<'input>:
	for<'x> Listenable<dyn CobolPreprocessorListener<'input> + 'x > + 
	ParserRuleContext<'input, TF=LocalTokenFactory<'input>, Ctx=CobolPreprocessorParserContextType>
{}

antlr4rust::coerce_from!{ 'input : CobolPreprocessorParserContext<'input> }

impl<'input> CobolPreprocessorParserContext<'input> for TerminalNode<'input,CobolPreprocessorParserContextType> {}
impl<'input> CobolPreprocessorParserContext<'input> for ErrorNode<'input,CobolPreprocessorParserContextType> {}

antlr4rust::tid! { impl<'input> TidAble<'input> for dyn CobolPreprocessorParserContext<'input> + 'input }

antlr4rust::tid! { impl<'input> TidAble<'input> for dyn CobolPreprocessorListener<'input> + 'input }

pub struct CobolPreprocessorParserContextType;
antlr4rust::tid!{CobolPreprocessorParserContextType}

impl<'input> ParserNodeType<'input> for CobolPreprocessorParserContextType{
	type TF = LocalTokenFactory<'input>;
	type Type = dyn CobolPreprocessorParserContext<'input> + 'input;
}

impl<'input, I> Deref for CobolPreprocessorParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
    type Target = BaseParserType<'input,I>;

    fn deref(&self) -> &Self::Target {
        &self.base
    }
}

impl<'input, I> DerefMut for CobolPreprocessorParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.base
    }
}

pub struct CobolPreprocessorParserExt<'input>{
	_pd: PhantomData<&'input str>,
}

impl<'input> CobolPreprocessorParserExt<'input>{
}
antlr4rust::tid! { CobolPreprocessorParserExt<'a> }

impl<'input> TokenAware<'input> for CobolPreprocessorParserExt<'input>{
	type TF = LocalTokenFactory<'input>;
}

impl<'input,I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>> ParserRecog<'input, BaseParserType<'input,I>> for CobolPreprocessorParserExt<'input>{}

impl<'input,I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>> Actions<'input, BaseParserType<'input,I>> for CobolPreprocessorParserExt<'input>{
	fn get_grammar_file_name(&self) -> & str{ "CobolPreprocessor.g4"}

   	fn get_rule_names(&self) -> &[& str] {&ruleNames}

   	fn get_vocabulary(&self) -> &dyn Vocabulary { &**VOCABULARY }
}
//------------------- startRule ----------------
pub type StartRuleContextAll<'input> = StartRuleContext<'input>;


pub type StartRuleContext<'input> = BaseParserRuleContext<'input,StartRuleContextExt<'input>>;

#[derive(Clone)]
pub struct StartRuleContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> CobolPreprocessorParserContext<'input> for StartRuleContext<'input>{}

impl<'input,'a> Listenable<dyn CobolPreprocessorListener<'input> + 'a> for StartRuleContext<'input>{
		fn enter(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.enter_every_rule(self)?;
			listener.enter_startRule(self);
			Ok(())
		}fn exit(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.exit_startRule(self);
			listener.exit_every_rule(self)?;
			Ok(())
		}
}

impl<'input> CustomRuleContext<'input> for StartRuleContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = CobolPreprocessorParserContextType;
	fn get_rule_index(&self) -> usize { RULE_startRule }
	//fn type_rule_index() -> usize where Self: Sized { RULE_startRule }
}
antlr4rust::tid!{StartRuleContextExt<'a>}

impl<'input> StartRuleContextExt<'input>{
	fn new(parent: Option<Rc<dyn CobolPreprocessorParserContext<'input> + 'input > >, invoking_state: i32) -> Rc<StartRuleContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,StartRuleContextExt{

				ph:PhantomData
			}),
		)
	}
}

pub trait StartRuleContextAttrs<'input>: CobolPreprocessorParserContext<'input> + BorrowMut<StartRuleContextExt<'input>>{

/// Retrieves first TerminalNode corresponding to token EOF
/// Returns `None` if there is no child corresponding to token EOF
fn EOF(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_EOF, 0)
}
fn compilerOptions_all(&self) ->  Vec<Rc<CompilerOptionsContextAll<'input>>> where Self:Sized{
	self.children_of_type()
}
fn compilerOptions(&self, i: usize) -> Option<Rc<CompilerOptionsContextAll<'input>>> where Self:Sized{
	self.child_of_type(i)
}
fn copyStatement_all(&self) ->  Vec<Rc<CopyStatementContextAll<'input>>> where Self:Sized{
	self.children_of_type()
}
fn copyStatement(&self, i: usize) -> Option<Rc<CopyStatementContextAll<'input>>> where Self:Sized{
	self.child_of_type(i)
}
fn execCicsStatement_all(&self) ->  Vec<Rc<ExecCicsStatementContextAll<'input>>> where Self:Sized{
	self.children_of_type()
}
fn execCicsStatement(&self, i: usize) -> Option<Rc<ExecCicsStatementContextAll<'input>>> where Self:Sized{
	self.child_of_type(i)
}
fn execSqlStatement_all(&self) ->  Vec<Rc<ExecSqlStatementContextAll<'input>>> where Self:Sized{
	self.children_of_type()
}
fn execSqlStatement(&self, i: usize) -> Option<Rc<ExecSqlStatementContextAll<'input>>> where Self:Sized{
	self.child_of_type(i)
}
fn execSqlImsStatement_all(&self) ->  Vec<Rc<ExecSqlImsStatementContextAll<'input>>> where Self:Sized{
	self.children_of_type()
}
fn execSqlImsStatement(&self, i: usize) -> Option<Rc<ExecSqlImsStatementContextAll<'input>>> where Self:Sized{
	self.child_of_type(i)
}
fn replaceOffStatement_all(&self) ->  Vec<Rc<ReplaceOffStatementContextAll<'input>>> where Self:Sized{
	self.children_of_type()
}
fn replaceOffStatement(&self, i: usize) -> Option<Rc<ReplaceOffStatementContextAll<'input>>> where Self:Sized{
	self.child_of_type(i)
}
fn replaceArea_all(&self) ->  Vec<Rc<ReplaceAreaContextAll<'input>>> where Self:Sized{
	self.children_of_type()
}
fn replaceArea(&self, i: usize) -> Option<Rc<ReplaceAreaContextAll<'input>>> where Self:Sized{
	self.child_of_type(i)
}
fn ejectStatement_all(&self) ->  Vec<Rc<EjectStatementContextAll<'input>>> where Self:Sized{
	self.children_of_type()
}
fn ejectStatement(&self, i: usize) -> Option<Rc<EjectStatementContextAll<'input>>> where Self:Sized{
	self.child_of_type(i)
}
fn skipStatement_all(&self) ->  Vec<Rc<SkipStatementContextAll<'input>>> where Self:Sized{
	self.children_of_type()
}
fn skipStatement(&self, i: usize) -> Option<Rc<SkipStatementContextAll<'input>>> where Self:Sized{
	self.child_of_type(i)
}
fn titleStatement_all(&self) ->  Vec<Rc<TitleStatementContextAll<'input>>> where Self:Sized{
	self.children_of_type()
}
fn titleStatement(&self, i: usize) -> Option<Rc<TitleStatementContextAll<'input>>> where Self:Sized{
	self.child_of_type(i)
}
fn charDataLine_all(&self) ->  Vec<Rc<CharDataLineContextAll<'input>>> where Self:Sized{
	self.children_of_type()
}
fn charDataLine(&self, i: usize) -> Option<Rc<CharDataLineContextAll<'input>>> where Self:Sized{
	self.child_of_type(i)
}
/// Retrieves all `TerminalNode`s corresponding to token NEWLINE in current rule
fn NEWLINE_all(&self) -> Vec<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>>  where Self:Sized{
	self.children_of_type()
}
/// Retrieves 'i's TerminalNode corresponding to token NEWLINE, starting from 0.
/// Returns `None` if number of children corresponding to token NEWLINE is less or equal than `i`.
fn NEWLINE(&self, i: usize) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NEWLINE, i)
}

}

impl<'input> StartRuleContextAttrs<'input> for StartRuleContext<'input>{}

impl<'input, I> CobolPreprocessorParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	pub fn startRule(&mut self,)
	-> Result<Rc<StartRuleContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = StartRuleContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 0, RULE_startRule);
        let mut _localctx: Rc<StartRuleContextAll> = _localctx;
		let mut _la: i32 = -1;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1)?;
			recog.base.enter_outer_alt(None, 1)?;
			{
			recog.base.set_state(74);
			recog.err_handler.sync(&mut recog.base)?;
			_la = recog.base.input.la(1);
			while (((_la) & !0x3f) == 0 && ((1usize << _la) & 4294705150) != 0) || ((((_la - 32)) & !0x3f) == 0 && ((1usize << (_la - 32)) & 3757047807) != 0) || ((((_la - 64)) & !0x3f) == 0 && ((1usize << (_la - 64)) & 4294959103) != 0) || ((((_la - 96)) & !0x3f) == 0 && ((1usize << (_la - 96)) & 4294967295) != 0) || ((((_la - 128)) & !0x3f) == 0 && ((1usize << (_la - 128)) & 4294967295) != 0) || ((((_la - 160)) & !0x3f) == 0 && ((1usize << (_la - 160)) & 4227858431) != 0) || ((((_la - 192)) & !0x3f) == 0 && ((1usize << (_la - 192)) & 4294967295) != 0) || ((((_la - 224)) & !0x3f) == 0 && ((1usize << (_la - 224)) & 4292861951) != 0) || ((((_la - 256)) & !0x3f) == 0 && ((1usize << (_la - 256)) & 3992977271) != 0) || ((((_la - 288)) & !0x3f) == 0 && ((1usize << (_la - 288)) & 19) != 0) {
				{
				recog.base.set_state(72);
				recog.err_handler.sync(&mut recog.base)?;
				match  recog.interpreter.adaptive_predict(0,&mut recog.base)? {
					1 =>{
						{
						/*InvokeRule compilerOptions*/
						recog.base.set_state(60);
						recog.compilerOptions()?;

						}
					}
				,
					2 =>{
						{
						/*InvokeRule copyStatement*/
						recog.base.set_state(61);
						recog.copyStatement()?;

						}
					}
				,
					3 =>{
						{
						/*InvokeRule execCicsStatement*/
						recog.base.set_state(62);
						recog.execCicsStatement()?;

						}
					}
				,
					4 =>{
						{
						/*InvokeRule execSqlStatement*/
						recog.base.set_state(63);
						recog.execSqlStatement()?;

						}
					}
				,
					5 =>{
						{
						/*InvokeRule execSqlImsStatement*/
						recog.base.set_state(64);
						recog.execSqlImsStatement()?;

						}
					}
				,
					6 =>{
						{
						/*InvokeRule replaceOffStatement*/
						recog.base.set_state(65);
						recog.replaceOffStatement()?;

						}
					}
				,
					7 =>{
						{
						/*InvokeRule replaceArea*/
						recog.base.set_state(66);
						recog.replaceArea()?;

						}
					}
				,
					8 =>{
						{
						/*InvokeRule ejectStatement*/
						recog.base.set_state(67);
						recog.ejectStatement()?;

						}
					}
				,
					9 =>{
						{
						/*InvokeRule skipStatement*/
						recog.base.set_state(68);
						recog.skipStatement()?;

						}
					}
				,
					10 =>{
						{
						/*InvokeRule titleStatement*/
						recog.base.set_state(69);
						recog.titleStatement()?;

						}
					}
				,
					11 =>{
						{
						/*InvokeRule charDataLine*/
						recog.base.set_state(70);
						recog.charDataLine()?;

						}
					}
				,
					12 =>{
						{
						recog.base.set_state(71);
						recog.base.match_token(CobolPreprocessor_NEWLINE,&mut recog.err_handler)?;

						}
					}

					_ => {}
				}
				}
				recog.base.set_state(76);
				recog.err_handler.sync(&mut recog.base)?;
				_la = recog.base.input.la(1);
			}
			recog.base.set_state(77);
			recog.base.match_token(CobolPreprocessor_EOF,&mut recog.err_handler)?;

			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule()?;

		Ok(_localctx)
	}
}
//------------------- compilerOptions ----------------
pub type CompilerOptionsContextAll<'input> = CompilerOptionsContext<'input>;


pub type CompilerOptionsContext<'input> = BaseParserRuleContext<'input,CompilerOptionsContextExt<'input>>;

#[derive(Clone)]
pub struct CompilerOptionsContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> CobolPreprocessorParserContext<'input> for CompilerOptionsContext<'input>{}

impl<'input,'a> Listenable<dyn CobolPreprocessorListener<'input> + 'a> for CompilerOptionsContext<'input>{
		fn enter(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.enter_every_rule(self)?;
			listener.enter_compilerOptions(self);
			Ok(())
		}fn exit(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.exit_compilerOptions(self);
			listener.exit_every_rule(self)?;
			Ok(())
		}
}

impl<'input> CustomRuleContext<'input> for CompilerOptionsContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = CobolPreprocessorParserContextType;
	fn get_rule_index(&self) -> usize { RULE_compilerOptions }
	//fn type_rule_index() -> usize where Self: Sized { RULE_compilerOptions }
}
antlr4rust::tid!{CompilerOptionsContextExt<'a>}

impl<'input> CompilerOptionsContextExt<'input>{
	fn new(parent: Option<Rc<dyn CobolPreprocessorParserContext<'input> + 'input > >, invoking_state: i32) -> Rc<CompilerOptionsContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,CompilerOptionsContextExt{

				ph:PhantomData
			}),
		)
	}
}

pub trait CompilerOptionsContextAttrs<'input>: CobolPreprocessorParserContext<'input> + BorrowMut<CompilerOptionsContextExt<'input>>{

/// Retrieves first TerminalNode corresponding to token PROCESS
/// Returns `None` if there is no child corresponding to token PROCESS
fn PROCESS(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_PROCESS, 0)
}
/// Retrieves first TerminalNode corresponding to token CBL
/// Returns `None` if there is no child corresponding to token CBL
fn CBL(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_CBL, 0)
}
fn compilerOption_all(&self) ->  Vec<Rc<CompilerOptionContextAll<'input>>> where Self:Sized{
	self.children_of_type()
}
fn compilerOption(&self, i: usize) -> Option<Rc<CompilerOptionContextAll<'input>>> where Self:Sized{
	self.child_of_type(i)
}
fn compilerXOpts_all(&self) ->  Vec<Rc<CompilerXOptsContextAll<'input>>> where Self:Sized{
	self.children_of_type()
}
fn compilerXOpts(&self, i: usize) -> Option<Rc<CompilerXOptsContextAll<'input>>> where Self:Sized{
	self.child_of_type(i)
}
/// Retrieves all `TerminalNode`s corresponding to token COMMACHAR in current rule
fn COMMACHAR_all(&self) -> Vec<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>>  where Self:Sized{
	self.children_of_type()
}
/// Retrieves 'i's TerminalNode corresponding to token COMMACHAR, starting from 0.
/// Returns `None` if number of children corresponding to token COMMACHAR is less or equal than `i`.
fn COMMACHAR(&self, i: usize) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_COMMACHAR, i)
}

}

impl<'input> CompilerOptionsContextAttrs<'input> for CompilerOptionsContext<'input>{}

impl<'input, I> CobolPreprocessorParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	pub fn compilerOptions(&mut self,)
	-> Result<Rc<CompilerOptionsContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = CompilerOptionsContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 2, RULE_compilerOptions);
        let mut _localctx: Rc<CompilerOptionsContextAll> = _localctx;
		let mut _la: i32 = -1;
		let result: Result<(), ANTLRError> = (|| {

			let mut _alt: i32;
			//recog.base.enter_outer_alt(_localctx.clone(), 1)?;
			recog.base.enter_outer_alt(None, 1)?;
			{
			recog.base.set_state(79);
			_la = recog.base.input.la(1);
			if { !(_la==CobolPreprocessor_CBL || _la==CobolPreprocessor_PROCESS) } {
				recog.err_handler.recover_inline(&mut recog.base)?;

			}
			else {
				if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
				recog.err_handler.report_match(&mut recog.base);
				recog.base.consume(&mut recog.err_handler);
			}
			recog.base.set_state(85); 
			recog.err_handler.sync(&mut recog.base)?;
			_alt = 1;
			loop {
				match _alt {
				    x if x == 1=>
					{
					recog.base.set_state(85);
					recog.err_handler.sync(&mut recog.base)?;
					match recog.base.input.la(1) {
					CobolPreprocessor_ADATA |CobolPreprocessor_ADV |CobolPreprocessor_APOST |
					CobolPreprocessor_AR |CobolPreprocessor_ARITH |CobolPreprocessor_AWO |
					CobolPreprocessor_BLOCK0 |CobolPreprocessor_BUF |CobolPreprocessor_BUFSIZE |
					CobolPreprocessor_CBLCARD |CobolPreprocessor_CICS |CobolPreprocessor_COBOL2 |
					CobolPreprocessor_COBOL3 |CobolPreprocessor_CODEPAGE |CobolPreprocessor_COMPILE |
					CobolPreprocessor_CP |CobolPreprocessor_CPP |CobolPreprocessor_CPSM |
					CobolPreprocessor_CURR |CobolPreprocessor_CURRENCY |CobolPreprocessor_DATA |
					CobolPreprocessor_DATEPROC |CobolPreprocessor_DBCS |CobolPreprocessor_DEBUG |
					CobolPreprocessor_DECK |CobolPreprocessor_DIAGTRUNC |CobolPreprocessor_DLL |
					CobolPreprocessor_DP |CobolPreprocessor_DTR |CobolPreprocessor_DU |
					CobolPreprocessor_DUMP |CobolPreprocessor_DYN |CobolPreprocessor_DYNAM |
					CobolPreprocessor_EDF |CobolPreprocessor_EPILOG |CobolPreprocessor_EXIT |
					CobolPreprocessor_EXP |CobolPreprocessor_EXPORTALL |CobolPreprocessor_FASTSRT |
					CobolPreprocessor_FEPI |CobolPreprocessor_FLAG |CobolPreprocessor_FLAGSTD |
					CobolPreprocessor_FSRT |CobolPreprocessor_GDS |CobolPreprocessor_GRAPHIC |
					CobolPreprocessor_INTDATE |CobolPreprocessor_LANG |CobolPreprocessor_LANGUAGE |
					CobolPreprocessor_LC |CobolPreprocessor_LEASM |CobolPreprocessor_LENGTH |
					CobolPreprocessor_LIB |CobolPreprocessor_LIN |CobolPreprocessor_LINECOUNT |
					CobolPreprocessor_LINKAGE |CobolPreprocessor_LIST |CobolPreprocessor_MAP |
					CobolPreprocessor_MARGINS |CobolPreprocessor_MD |CobolPreprocessor_MDECK |
					CobolPreprocessor_NAME |CobolPreprocessor_NATLANG |CobolPreprocessor_NOADATA |
					CobolPreprocessor_NOADV |CobolPreprocessor_NOAWO |CobolPreprocessor_NOBLOCK0 |
					CobolPreprocessor_NOC |CobolPreprocessor_NOCBLCARD |CobolPreprocessor_NOCICS |
					CobolPreprocessor_NOCMPR2 |CobolPreprocessor_NOCOMPILE |CobolPreprocessor_NOCPSM |
					CobolPreprocessor_NOCURR |CobolPreprocessor_NOCURRENCY |CobolPreprocessor_NOD |
					CobolPreprocessor_NODATEPROC |CobolPreprocessor_NODBCS |CobolPreprocessor_NODE |
					CobolPreprocessor_NODEBUG |CobolPreprocessor_NODECK |CobolPreprocessor_NODIAGTRUNC |
					CobolPreprocessor_NODLL |CobolPreprocessor_NODU |CobolPreprocessor_NODUMP |
					CobolPreprocessor_NODP |CobolPreprocessor_NODTR |CobolPreprocessor_NODYN |
					CobolPreprocessor_NODYNAM |CobolPreprocessor_NOEDF |CobolPreprocessor_NOEPILOG |
					CobolPreprocessor_NOEXIT |CobolPreprocessor_NOEXP |CobolPreprocessor_NOEXPORTALL |
					CobolPreprocessor_NOF |CobolPreprocessor_NOFASTSRT |CobolPreprocessor_NOFEPI |
					CobolPreprocessor_NOFLAG |CobolPreprocessor_NOFLAGMIG |CobolPreprocessor_NOFLAGSTD |
					CobolPreprocessor_NOFSRT |CobolPreprocessor_NOGRAPHIC |CobolPreprocessor_NOLENGTH |
					CobolPreprocessor_NOLIB |CobolPreprocessor_NOLINKAGE |CobolPreprocessor_NOLIST |
					CobolPreprocessor_NOMAP |CobolPreprocessor_NOMD |CobolPreprocessor_NOMDECK |
					CobolPreprocessor_NONAME |CobolPreprocessor_NONUM |CobolPreprocessor_NONUMBER |
					CobolPreprocessor_NOOBJ |CobolPreprocessor_NOOBJECT |CobolPreprocessor_NOOFF |
					CobolPreprocessor_NOOFFSET |CobolPreprocessor_NOOPSEQUENCE |CobolPreprocessor_NOOPT |
					CobolPreprocessor_NOOPTIMIZE |CobolPreprocessor_NOOPTIONS |CobolPreprocessor_NOP |
					CobolPreprocessor_NOPROLOG |CobolPreprocessor_NORENT |CobolPreprocessor_NOS |
					CobolPreprocessor_NOSEQ |CobolPreprocessor_NOSOURCE |CobolPreprocessor_NOSPIE |
					CobolPreprocessor_NOSQL |CobolPreprocessor_NOSQLC |CobolPreprocessor_NOSQLCCSID |
					CobolPreprocessor_NOSSR |CobolPreprocessor_NOSSRANGE |CobolPreprocessor_NOSTDTRUNC |
					CobolPreprocessor_NOSEQUENCE |CobolPreprocessor_NOTERM |CobolPreprocessor_NOTERMINAL |
					CobolPreprocessor_NOTEST |CobolPreprocessor_NOTHREAD |CobolPreprocessor_NOVBREF |
					CobolPreprocessor_NOWD |CobolPreprocessor_NOWORD |CobolPreprocessor_NOX |
					CobolPreprocessor_NOXREF |CobolPreprocessor_NOZWB |CobolPreprocessor_NS |
					CobolPreprocessor_NSEQ |CobolPreprocessor_NSYMBOL |CobolPreprocessor_NUM |
					CobolPreprocessor_NUMBER |CobolPreprocessor_NUMPROC |CobolPreprocessor_OBJ |
					CobolPreprocessor_OBJECT |CobolPreprocessor_OFF |CobolPreprocessor_OFFSET |
					CobolPreprocessor_OP |CobolPreprocessor_OPMARGINS |CobolPreprocessor_OPSEQUENCE |
					CobolPreprocessor_OPT |CobolPreprocessor_OPTFILE |CobolPreprocessor_OPTIMIZE |
					CobolPreprocessor_OPTIONS |CobolPreprocessor_OUT |CobolPreprocessor_OUTDD |
					CobolPreprocessor_PGMN |CobolPreprocessor_PGMNAME |CobolPreprocessor_PROLOG |
					CobolPreprocessor_QUOTE |CobolPreprocessor_RENT |CobolPreprocessor_RMODE |
					CobolPreprocessor_SEQ |CobolPreprocessor_SEQUENCE |CobolPreprocessor_SIZE |
					CobolPreprocessor_SOURCE |CobolPreprocessor_SP |CobolPreprocessor_SPACE |
					CobolPreprocessor_SPIE |CobolPreprocessor_SQL |CobolPreprocessor_SQLC |
					CobolPreprocessor_SQLCCSID |CobolPreprocessor_SSR |CobolPreprocessor_SSRANGE |
					CobolPreprocessor_SYSEIB |CobolPreprocessor_SZ |CobolPreprocessor_TERM |
					CobolPreprocessor_TERMINAL |CobolPreprocessor_TEST |CobolPreprocessor_THREAD |
					CobolPreprocessor_TRUNC |CobolPreprocessor_VBREF |CobolPreprocessor_WD |
					CobolPreprocessor_WORD |CobolPreprocessor_XMLPARSE |CobolPreprocessor_XP |
					CobolPreprocessor_XREF |CobolPreprocessor_YEARWINDOW |CobolPreprocessor_YW |
					CobolPreprocessor_ZWB |CobolPreprocessor_C_CHAR |CobolPreprocessor_D_CHAR |
					CobolPreprocessor_F_CHAR |CobolPreprocessor_Q_CHAR |CobolPreprocessor_S_CHAR |
					CobolPreprocessor_X_CHAR |CobolPreprocessor_COMMACHAR 
						=> {
							{
							recog.base.set_state(81);
							recog.err_handler.sync(&mut recog.base)?;
							_la = recog.base.input.la(1);
							if _la==CobolPreprocessor_COMMACHAR {
								{
								recog.base.set_state(80);
								recog.base.match_token(CobolPreprocessor_COMMACHAR,&mut recog.err_handler)?;

								}
							}

							/*InvokeRule compilerOption*/
							recog.base.set_state(83);
							recog.compilerOption()?;

							}
						}

					CobolPreprocessor_XOPTS 
						=> {
							{
							/*InvokeRule compilerXOpts*/
							recog.base.set_state(84);
							recog.compilerXOpts()?;

							}
						}

						_ => Err(ANTLRError::NoAltError(NoViableAltError::new(&mut recog.base)))?
					}
					}

				_ => Err(ANTLRError::NoAltError(NoViableAltError::new(&mut recog.base)))?
				}
				recog.base.set_state(87); 
				recog.err_handler.sync(&mut recog.base)?;
				_alt = recog.interpreter.adaptive_predict(4,&mut recog.base)?;
				if _alt==2 || _alt==INVALID_ALT { break }
			}
			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule()?;

		Ok(_localctx)
	}
}
//------------------- compilerXOpts ----------------
pub type CompilerXOptsContextAll<'input> = CompilerXOptsContext<'input>;


pub type CompilerXOptsContext<'input> = BaseParserRuleContext<'input,CompilerXOptsContextExt<'input>>;

#[derive(Clone)]
pub struct CompilerXOptsContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> CobolPreprocessorParserContext<'input> for CompilerXOptsContext<'input>{}

impl<'input,'a> Listenable<dyn CobolPreprocessorListener<'input> + 'a> for CompilerXOptsContext<'input>{
		fn enter(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.enter_every_rule(self)?;
			listener.enter_compilerXOpts(self);
			Ok(())
		}fn exit(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.exit_compilerXOpts(self);
			listener.exit_every_rule(self)?;
			Ok(())
		}
}

impl<'input> CustomRuleContext<'input> for CompilerXOptsContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = CobolPreprocessorParserContextType;
	fn get_rule_index(&self) -> usize { RULE_compilerXOpts }
	//fn type_rule_index() -> usize where Self: Sized { RULE_compilerXOpts }
}
antlr4rust::tid!{CompilerXOptsContextExt<'a>}

impl<'input> CompilerXOptsContextExt<'input>{
	fn new(parent: Option<Rc<dyn CobolPreprocessorParserContext<'input> + 'input > >, invoking_state: i32) -> Rc<CompilerXOptsContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,CompilerXOptsContextExt{

				ph:PhantomData
			}),
		)
	}
}

pub trait CompilerXOptsContextAttrs<'input>: CobolPreprocessorParserContext<'input> + BorrowMut<CompilerXOptsContextExt<'input>>{

/// Retrieves first TerminalNode corresponding to token XOPTS
/// Returns `None` if there is no child corresponding to token XOPTS
fn XOPTS(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_XOPTS, 0)
}
/// Retrieves first TerminalNode corresponding to token LPARENCHAR
/// Returns `None` if there is no child corresponding to token LPARENCHAR
fn LPARENCHAR(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_LPARENCHAR, 0)
}
fn compilerOption_all(&self) ->  Vec<Rc<CompilerOptionContextAll<'input>>> where Self:Sized{
	self.children_of_type()
}
fn compilerOption(&self, i: usize) -> Option<Rc<CompilerOptionContextAll<'input>>> where Self:Sized{
	self.child_of_type(i)
}
/// Retrieves first TerminalNode corresponding to token RPARENCHAR
/// Returns `None` if there is no child corresponding to token RPARENCHAR
fn RPARENCHAR(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_RPARENCHAR, 0)
}
/// Retrieves all `TerminalNode`s corresponding to token COMMACHAR in current rule
fn COMMACHAR_all(&self) -> Vec<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>>  where Self:Sized{
	self.children_of_type()
}
/// Retrieves 'i's TerminalNode corresponding to token COMMACHAR, starting from 0.
/// Returns `None` if number of children corresponding to token COMMACHAR is less or equal than `i`.
fn COMMACHAR(&self, i: usize) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_COMMACHAR, i)
}

}

impl<'input> CompilerXOptsContextAttrs<'input> for CompilerXOptsContext<'input>{}

impl<'input, I> CobolPreprocessorParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	pub fn compilerXOpts(&mut self,)
	-> Result<Rc<CompilerXOptsContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = CompilerXOptsContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 4, RULE_compilerXOpts);
        let mut _localctx: Rc<CompilerXOptsContextAll> = _localctx;
		let mut _la: i32 = -1;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1)?;
			recog.base.enter_outer_alt(None, 1)?;
			{
			recog.base.set_state(89);
			recog.base.match_token(CobolPreprocessor_XOPTS,&mut recog.err_handler)?;

			recog.base.set_state(90);
			recog.base.match_token(CobolPreprocessor_LPARENCHAR,&mut recog.err_handler)?;

			/*InvokeRule compilerOption*/
			recog.base.set_state(91);
			recog.compilerOption()?;

			recog.base.set_state(98);
			recog.err_handler.sync(&mut recog.base)?;
			_la = recog.base.input.la(1);
			while (((_la) & !0x3f) == 0 && ((1usize << _la) & 3715528134) != 0) || ((((_la - 32)) & !0x3f) == 0 && ((1usize << (_la - 32)) & 4146134903) != 0) || ((((_la - 64)) & !0x3f) == 0 && ((1usize << (_la - 64)) & 1813969997) != 0) || ((((_la - 97)) & !0x3f) == 0 && ((1usize << (_la - 97)) & 4294966985) != 0) || ((((_la - 129)) & !0x3f) == 0 && ((1usize << (_la - 129)) & 4294934523) != 0) || ((((_la - 161)) & !0x3f) == 0 && ((1usize << (_la - 161)) & 4286578295) != 0) || ((((_la - 193)) & !0x3f) == 0 && ((1usize << (_la - 193)) & 661126591) != 0) || ((((_la - 226)) & !0x3f) == 0 && ((1usize << (_la - 226)) & 2482178043) != 0) || ((((_la - 258)) & !0x3f) == 0 && ((1usize << (_la - 258)) & 21770215) != 0) {
				{
				{
				recog.base.set_state(93);
				recog.err_handler.sync(&mut recog.base)?;
				_la = recog.base.input.la(1);
				if _la==CobolPreprocessor_COMMACHAR {
					{
					recog.base.set_state(92);
					recog.base.match_token(CobolPreprocessor_COMMACHAR,&mut recog.err_handler)?;

					}
				}

				/*InvokeRule compilerOption*/
				recog.base.set_state(95);
				recog.compilerOption()?;

				}
				}
				recog.base.set_state(100);
				recog.err_handler.sync(&mut recog.base)?;
				_la = recog.base.input.la(1);
			}
			recog.base.set_state(101);
			recog.base.match_token(CobolPreprocessor_RPARENCHAR,&mut recog.err_handler)?;

			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule()?;

		Ok(_localctx)
	}
}
//------------------- compilerOption ----------------
pub type CompilerOptionContextAll<'input> = CompilerOptionContext<'input>;


pub type CompilerOptionContext<'input> = BaseParserRuleContext<'input,CompilerOptionContextExt<'input>>;

#[derive(Clone)]
pub struct CompilerOptionContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> CobolPreprocessorParserContext<'input> for CompilerOptionContext<'input>{}

impl<'input,'a> Listenable<dyn CobolPreprocessorListener<'input> + 'a> for CompilerOptionContext<'input>{
		fn enter(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.enter_every_rule(self)?;
			listener.enter_compilerOption(self);
			Ok(())
		}fn exit(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.exit_compilerOption(self);
			listener.exit_every_rule(self)?;
			Ok(())
		}
}

impl<'input> CustomRuleContext<'input> for CompilerOptionContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = CobolPreprocessorParserContextType;
	fn get_rule_index(&self) -> usize { RULE_compilerOption }
	//fn type_rule_index() -> usize where Self: Sized { RULE_compilerOption }
}
antlr4rust::tid!{CompilerOptionContextExt<'a>}

impl<'input> CompilerOptionContextExt<'input>{
	fn new(parent: Option<Rc<dyn CobolPreprocessorParserContext<'input> + 'input > >, invoking_state: i32) -> Rc<CompilerOptionContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,CompilerOptionContextExt{

				ph:PhantomData
			}),
		)
	}
}

pub trait CompilerOptionContextAttrs<'input>: CobolPreprocessorParserContext<'input> + BorrowMut<CompilerOptionContextExt<'input>>{

/// Retrieves first TerminalNode corresponding to token ADATA
/// Returns `None` if there is no child corresponding to token ADATA
fn ADATA(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_ADATA, 0)
}
/// Retrieves first TerminalNode corresponding to token ADV
/// Returns `None` if there is no child corresponding to token ADV
fn ADV(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_ADV, 0)
}
/// Retrieves first TerminalNode corresponding to token APOST
/// Returns `None` if there is no child corresponding to token APOST
fn APOST(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_APOST, 0)
}
/// Retrieves first TerminalNode corresponding to token LPARENCHAR
/// Returns `None` if there is no child corresponding to token LPARENCHAR
fn LPARENCHAR(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_LPARENCHAR, 0)
}
/// Retrieves first TerminalNode corresponding to token RPARENCHAR
/// Returns `None` if there is no child corresponding to token RPARENCHAR
fn RPARENCHAR(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_RPARENCHAR, 0)
}
/// Retrieves first TerminalNode corresponding to token ARITH
/// Returns `None` if there is no child corresponding to token ARITH
fn ARITH(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_ARITH, 0)
}
/// Retrieves first TerminalNode corresponding to token AR
/// Returns `None` if there is no child corresponding to token AR
fn AR(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_AR, 0)
}
/// Retrieves first TerminalNode corresponding to token EXTEND
/// Returns `None` if there is no child corresponding to token EXTEND
fn EXTEND(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_EXTEND, 0)
}
/// Retrieves all `TerminalNode`s corresponding to token E_CHAR in current rule
fn E_CHAR_all(&self) -> Vec<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>>  where Self:Sized{
	self.children_of_type()
}
/// Retrieves 'i's TerminalNode corresponding to token E_CHAR, starting from 0.
/// Returns `None` if number of children corresponding to token E_CHAR is less or equal than `i`.
fn E_CHAR(&self, i: usize) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_E_CHAR, i)
}
/// Retrieves first TerminalNode corresponding to token COMPAT
/// Returns `None` if there is no child corresponding to token COMPAT
fn COMPAT(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_COMPAT, 0)
}
/// Retrieves first TerminalNode corresponding to token C_CHAR
/// Returns `None` if there is no child corresponding to token C_CHAR
fn C_CHAR(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_C_CHAR, 0)
}
/// Retrieves first TerminalNode corresponding to token AWO
/// Returns `None` if there is no child corresponding to token AWO
fn AWO(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_AWO, 0)
}
/// Retrieves first TerminalNode corresponding to token BLOCK0
/// Returns `None` if there is no child corresponding to token BLOCK0
fn BLOCK0(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_BLOCK0, 0)
}
fn literal_all(&self) ->  Vec<Rc<LiteralContextAll<'input>>> where Self:Sized{
	self.children_of_type()
}
fn literal(&self, i: usize) -> Option<Rc<LiteralContextAll<'input>>> where Self:Sized{
	self.child_of_type(i)
}
/// Retrieves first TerminalNode corresponding to token BUFSIZE
/// Returns `None` if there is no child corresponding to token BUFSIZE
fn BUFSIZE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_BUFSIZE, 0)
}
/// Retrieves first TerminalNode corresponding to token BUF
/// Returns `None` if there is no child corresponding to token BUF
fn BUF(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_BUF, 0)
}
/// Retrieves first TerminalNode corresponding to token CBLCARD
/// Returns `None` if there is no child corresponding to token CBLCARD
fn CBLCARD(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_CBLCARD, 0)
}
/// Retrieves first TerminalNode corresponding to token CICS
/// Returns `None` if there is no child corresponding to token CICS
fn CICS(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_CICS, 0)
}
/// Retrieves first TerminalNode corresponding to token COBOL2
/// Returns `None` if there is no child corresponding to token COBOL2
fn COBOL2(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_COBOL2, 0)
}
/// Retrieves first TerminalNode corresponding to token COBOL3
/// Returns `None` if there is no child corresponding to token COBOL3
fn COBOL3(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_COBOL3, 0)
}
/// Retrieves first TerminalNode corresponding to token CODEPAGE
/// Returns `None` if there is no child corresponding to token CODEPAGE
fn CODEPAGE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_CODEPAGE, 0)
}
/// Retrieves first TerminalNode corresponding to token CP
/// Returns `None` if there is no child corresponding to token CP
fn CP(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_CP, 0)
}
/// Retrieves first TerminalNode corresponding to token COMPILE
/// Returns `None` if there is no child corresponding to token COMPILE
fn COMPILE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_COMPILE, 0)
}
/// Retrieves first TerminalNode corresponding to token CPP
/// Returns `None` if there is no child corresponding to token CPP
fn CPP(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_CPP, 0)
}
/// Retrieves first TerminalNode corresponding to token CPSM
/// Returns `None` if there is no child corresponding to token CPSM
fn CPSM(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_CPSM, 0)
}
/// Retrieves first TerminalNode corresponding to token CURRENCY
/// Returns `None` if there is no child corresponding to token CURRENCY
fn CURRENCY(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_CURRENCY, 0)
}
/// Retrieves first TerminalNode corresponding to token CURR
/// Returns `None` if there is no child corresponding to token CURR
fn CURR(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_CURR, 0)
}
/// Retrieves first TerminalNode corresponding to token DATA
/// Returns `None` if there is no child corresponding to token DATA
fn DATA(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_DATA, 0)
}
/// Retrieves first TerminalNode corresponding to token DATEPROC
/// Returns `None` if there is no child corresponding to token DATEPROC
fn DATEPROC(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_DATEPROC, 0)
}
/// Retrieves first TerminalNode corresponding to token DP
/// Returns `None` if there is no child corresponding to token DP
fn DP(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_DP, 0)
}
/// Retrieves all `TerminalNode`s corresponding to token COMMACHAR in current rule
fn COMMACHAR_all(&self) -> Vec<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>>  where Self:Sized{
	self.children_of_type()
}
/// Retrieves 'i's TerminalNode corresponding to token COMMACHAR, starting from 0.
/// Returns `None` if number of children corresponding to token COMMACHAR is less or equal than `i`.
fn COMMACHAR(&self, i: usize) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_COMMACHAR, i)
}
/// Retrieves first TerminalNode corresponding to token FLAG
/// Returns `None` if there is no child corresponding to token FLAG
fn FLAG(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_FLAG, 0)
}
/// Retrieves first TerminalNode corresponding to token NOFLAG
/// Returns `None` if there is no child corresponding to token NOFLAG
fn NOFLAG(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOFLAG, 0)
}
/// Retrieves first TerminalNode corresponding to token TRIG
/// Returns `None` if there is no child corresponding to token TRIG
fn TRIG(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_TRIG, 0)
}
/// Retrieves first TerminalNode corresponding to token NOTRIG
/// Returns `None` if there is no child corresponding to token NOTRIG
fn NOTRIG(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOTRIG, 0)
}
/// Retrieves first TerminalNode corresponding to token DBCS
/// Returns `None` if there is no child corresponding to token DBCS
fn DBCS(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_DBCS, 0)
}
/// Retrieves first TerminalNode corresponding to token DECK
/// Returns `None` if there is no child corresponding to token DECK
fn DECK(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_DECK, 0)
}
/// Retrieves first TerminalNode corresponding to token D_CHAR
/// Returns `None` if there is no child corresponding to token D_CHAR
fn D_CHAR(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_D_CHAR, 0)
}
/// Retrieves first TerminalNode corresponding to token DEBUG
/// Returns `None` if there is no child corresponding to token DEBUG
fn DEBUG(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_DEBUG, 0)
}
/// Retrieves first TerminalNode corresponding to token DIAGTRUNC
/// Returns `None` if there is no child corresponding to token DIAGTRUNC
fn DIAGTRUNC(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_DIAGTRUNC, 0)
}
/// Retrieves first TerminalNode corresponding to token DTR
/// Returns `None` if there is no child corresponding to token DTR
fn DTR(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_DTR, 0)
}
/// Retrieves first TerminalNode corresponding to token DLL
/// Returns `None` if there is no child corresponding to token DLL
fn DLL(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_DLL, 0)
}
/// Retrieves first TerminalNode corresponding to token DUMP
/// Returns `None` if there is no child corresponding to token DUMP
fn DUMP(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_DUMP, 0)
}
/// Retrieves first TerminalNode corresponding to token DU
/// Returns `None` if there is no child corresponding to token DU
fn DU(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_DU, 0)
}
/// Retrieves first TerminalNode corresponding to token DYNAM
/// Returns `None` if there is no child corresponding to token DYNAM
fn DYNAM(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_DYNAM, 0)
}
/// Retrieves first TerminalNode corresponding to token DYN
/// Returns `None` if there is no child corresponding to token DYN
fn DYN(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_DYN, 0)
}
/// Retrieves first TerminalNode corresponding to token EDF
/// Returns `None` if there is no child corresponding to token EDF
fn EDF(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_EDF, 0)
}
/// Retrieves first TerminalNode corresponding to token EPILOG
/// Returns `None` if there is no child corresponding to token EPILOG
fn EPILOG(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_EPILOG, 0)
}
/// Retrieves first TerminalNode corresponding to token EXIT
/// Returns `None` if there is no child corresponding to token EXIT
fn EXIT(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_EXIT, 0)
}
/// Retrieves first TerminalNode corresponding to token EXPORTALL
/// Returns `None` if there is no child corresponding to token EXPORTALL
fn EXPORTALL(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_EXPORTALL, 0)
}
/// Retrieves first TerminalNode corresponding to token EXP
/// Returns `None` if there is no child corresponding to token EXP
fn EXP(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_EXP, 0)
}
/// Retrieves first TerminalNode corresponding to token FASTSRT
/// Returns `None` if there is no child corresponding to token FASTSRT
fn FASTSRT(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_FASTSRT, 0)
}
/// Retrieves first TerminalNode corresponding to token FSRT
/// Returns `None` if there is no child corresponding to token FSRT
fn FSRT(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_FSRT, 0)
}
/// Retrieves first TerminalNode corresponding to token FEPI
/// Returns `None` if there is no child corresponding to token FEPI
fn FEPI(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_FEPI, 0)
}
/// Retrieves first TerminalNode corresponding to token F_CHAR
/// Returns `None` if there is no child corresponding to token F_CHAR
fn F_CHAR(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_F_CHAR, 0)
}
/// Retrieves all `TerminalNode`s corresponding to token I_CHAR in current rule
fn I_CHAR_all(&self) -> Vec<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>>  where Self:Sized{
	self.children_of_type()
}
/// Retrieves 'i's TerminalNode corresponding to token I_CHAR, starting from 0.
/// Returns `None` if number of children corresponding to token I_CHAR is less or equal than `i`.
fn I_CHAR(&self, i: usize) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_I_CHAR, i)
}
/// Retrieves all `TerminalNode`s corresponding to token S_CHAR in current rule
fn S_CHAR_all(&self) -> Vec<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>>  where Self:Sized{
	self.children_of_type()
}
/// Retrieves 'i's TerminalNode corresponding to token S_CHAR, starting from 0.
/// Returns `None` if number of children corresponding to token S_CHAR is less or equal than `i`.
fn S_CHAR(&self, i: usize) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_S_CHAR, i)
}
/// Retrieves all `TerminalNode`s corresponding to token U_CHAR in current rule
fn U_CHAR_all(&self) -> Vec<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>>  where Self:Sized{
	self.children_of_type()
}
/// Retrieves 'i's TerminalNode corresponding to token U_CHAR, starting from 0.
/// Returns `None` if number of children corresponding to token U_CHAR is less or equal than `i`.
fn U_CHAR(&self, i: usize) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_U_CHAR, i)
}
/// Retrieves all `TerminalNode`s corresponding to token W_CHAR in current rule
fn W_CHAR_all(&self) -> Vec<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>>  where Self:Sized{
	self.children_of_type()
}
/// Retrieves 'i's TerminalNode corresponding to token W_CHAR, starting from 0.
/// Returns `None` if number of children corresponding to token W_CHAR is less or equal than `i`.
fn W_CHAR(&self, i: usize) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_W_CHAR, i)
}
/// Retrieves first TerminalNode corresponding to token FLAGSTD
/// Returns `None` if there is no child corresponding to token FLAGSTD
fn FLAGSTD(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_FLAGSTD, 0)
}
/// Retrieves first TerminalNode corresponding to token M_CHAR
/// Returns `None` if there is no child corresponding to token M_CHAR
fn M_CHAR(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_M_CHAR, 0)
}
/// Retrieves first TerminalNode corresponding to token H_CHAR
/// Returns `None` if there is no child corresponding to token H_CHAR
fn H_CHAR(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_H_CHAR, 0)
}
/// Retrieves first TerminalNode corresponding to token DD
/// Returns `None` if there is no child corresponding to token DD
fn DD(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_DD, 0)
}
/// Retrieves first TerminalNode corresponding to token N_CHAR
/// Returns `None` if there is no child corresponding to token N_CHAR
fn N_CHAR(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_N_CHAR, 0)
}
/// Retrieves first TerminalNode corresponding to token NN
/// Returns `None` if there is no child corresponding to token NN
fn NN(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NN, 0)
}
/// Retrieves first TerminalNode corresponding to token SS
/// Returns `None` if there is no child corresponding to token SS
fn SS(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_SS, 0)
}
/// Retrieves first TerminalNode corresponding to token GDS
/// Returns `None` if there is no child corresponding to token GDS
fn GDS(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_GDS, 0)
}
/// Retrieves first TerminalNode corresponding to token GRAPHIC
/// Returns `None` if there is no child corresponding to token GRAPHIC
fn GRAPHIC(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_GRAPHIC, 0)
}
/// Retrieves first TerminalNode corresponding to token INTDATE
/// Returns `None` if there is no child corresponding to token INTDATE
fn INTDATE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_INTDATE, 0)
}
/// Retrieves first TerminalNode corresponding to token ANSI
/// Returns `None` if there is no child corresponding to token ANSI
fn ANSI(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_ANSI, 0)
}
/// Retrieves first TerminalNode corresponding to token LILIAN
/// Returns `None` if there is no child corresponding to token LILIAN
fn LILIAN(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_LILIAN, 0)
}
/// Retrieves first TerminalNode corresponding to token LANGUAGE
/// Returns `None` if there is no child corresponding to token LANGUAGE
fn LANGUAGE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_LANGUAGE, 0)
}
/// Retrieves first TerminalNode corresponding to token LANG
/// Returns `None` if there is no child corresponding to token LANG
fn LANG(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_LANG, 0)
}
/// Retrieves first TerminalNode corresponding to token ENGLISH
/// Returns `None` if there is no child corresponding to token ENGLISH
fn ENGLISH(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_ENGLISH, 0)
}
/// Retrieves first TerminalNode corresponding to token CS
/// Returns `None` if there is no child corresponding to token CS
fn CS(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_CS, 0)
}
/// Retrieves first TerminalNode corresponding to token EN
/// Returns `None` if there is no child corresponding to token EN
fn EN(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_EN, 0)
}
/// Retrieves first TerminalNode corresponding to token JA
/// Returns `None` if there is no child corresponding to token JA
fn JA(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_JA, 0)
}
/// Retrieves first TerminalNode corresponding to token JP
/// Returns `None` if there is no child corresponding to token JP
fn JP(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_JP, 0)
}
/// Retrieves first TerminalNode corresponding to token KA
/// Returns `None` if there is no child corresponding to token KA
fn KA(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_KA, 0)
}
/// Retrieves first TerminalNode corresponding to token UE
/// Returns `None` if there is no child corresponding to token UE
fn UE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_UE, 0)
}
/// Retrieves first TerminalNode corresponding to token LEASM
/// Returns `None` if there is no child corresponding to token LEASM
fn LEASM(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_LEASM, 0)
}
/// Retrieves first TerminalNode corresponding to token LENGTH
/// Returns `None` if there is no child corresponding to token LENGTH
fn LENGTH(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_LENGTH, 0)
}
/// Retrieves first TerminalNode corresponding to token LIB
/// Returns `None` if there is no child corresponding to token LIB
fn LIB(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_LIB, 0)
}
/// Retrieves first TerminalNode corresponding to token LIN
/// Returns `None` if there is no child corresponding to token LIN
fn LIN(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_LIN, 0)
}
/// Retrieves first TerminalNode corresponding to token LINECOUNT
/// Returns `None` if there is no child corresponding to token LINECOUNT
fn LINECOUNT(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_LINECOUNT, 0)
}
/// Retrieves first TerminalNode corresponding to token LC
/// Returns `None` if there is no child corresponding to token LC
fn LC(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_LC, 0)
}
/// Retrieves first TerminalNode corresponding to token LINKAGE
/// Returns `None` if there is no child corresponding to token LINKAGE
fn LINKAGE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_LINKAGE, 0)
}
/// Retrieves first TerminalNode corresponding to token LIST
/// Returns `None` if there is no child corresponding to token LIST
fn LIST(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_LIST, 0)
}
/// Retrieves first TerminalNode corresponding to token MAP
/// Returns `None` if there is no child corresponding to token MAP
fn MAP(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_MAP, 0)
}
/// Retrieves first TerminalNode corresponding to token MARGINS
/// Returns `None` if there is no child corresponding to token MARGINS
fn MARGINS(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_MARGINS, 0)
}
/// Retrieves first TerminalNode corresponding to token MDECK
/// Returns `None` if there is no child corresponding to token MDECK
fn MDECK(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_MDECK, 0)
}
/// Retrieves first TerminalNode corresponding to token MD
/// Returns `None` if there is no child corresponding to token MD
fn MD(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_MD, 0)
}
/// Retrieves first TerminalNode corresponding to token NOC
/// Returns `None` if there is no child corresponding to token NOC
fn NOC(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOC, 0)
}
/// Retrieves first TerminalNode corresponding to token NOCOMPILE
/// Returns `None` if there is no child corresponding to token NOCOMPILE
fn NOCOMPILE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOCOMPILE, 0)
}
/// Retrieves first TerminalNode corresponding to token NAME
/// Returns `None` if there is no child corresponding to token NAME
fn NAME(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NAME, 0)
}
/// Retrieves first TerminalNode corresponding to token ALIAS
/// Returns `None` if there is no child corresponding to token ALIAS
fn ALIAS(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_ALIAS, 0)
}
/// Retrieves first TerminalNode corresponding to token NOALIAS
/// Returns `None` if there is no child corresponding to token NOALIAS
fn NOALIAS(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOALIAS, 0)
}
/// Retrieves first TerminalNode corresponding to token NATLANG
/// Returns `None` if there is no child corresponding to token NATLANG
fn NATLANG(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NATLANG, 0)
}
/// Retrieves first TerminalNode corresponding to token NOADATA
/// Returns `None` if there is no child corresponding to token NOADATA
fn NOADATA(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOADATA, 0)
}
/// Retrieves first TerminalNode corresponding to token NOADV
/// Returns `None` if there is no child corresponding to token NOADV
fn NOADV(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOADV, 0)
}
/// Retrieves first TerminalNode corresponding to token NOAWO
/// Returns `None` if there is no child corresponding to token NOAWO
fn NOAWO(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOAWO, 0)
}
/// Retrieves first TerminalNode corresponding to token NOBLOCK0
/// Returns `None` if there is no child corresponding to token NOBLOCK0
fn NOBLOCK0(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOBLOCK0, 0)
}
/// Retrieves first TerminalNode corresponding to token NOCBLCARD
/// Returns `None` if there is no child corresponding to token NOCBLCARD
fn NOCBLCARD(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOCBLCARD, 0)
}
/// Retrieves first TerminalNode corresponding to token NOCICS
/// Returns `None` if there is no child corresponding to token NOCICS
fn NOCICS(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOCICS, 0)
}
/// Retrieves first TerminalNode corresponding to token NOCMPR2
/// Returns `None` if there is no child corresponding to token NOCMPR2
fn NOCMPR2(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOCMPR2, 0)
}
/// Retrieves first TerminalNode corresponding to token NOCPSM
/// Returns `None` if there is no child corresponding to token NOCPSM
fn NOCPSM(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOCPSM, 0)
}
/// Retrieves first TerminalNode corresponding to token NOCURRENCY
/// Returns `None` if there is no child corresponding to token NOCURRENCY
fn NOCURRENCY(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOCURRENCY, 0)
}
/// Retrieves first TerminalNode corresponding to token NOCURR
/// Returns `None` if there is no child corresponding to token NOCURR
fn NOCURR(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOCURR, 0)
}
/// Retrieves first TerminalNode corresponding to token NODATEPROC
/// Returns `None` if there is no child corresponding to token NODATEPROC
fn NODATEPROC(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NODATEPROC, 0)
}
/// Retrieves first TerminalNode corresponding to token NODP
/// Returns `None` if there is no child corresponding to token NODP
fn NODP(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NODP, 0)
}
/// Retrieves first TerminalNode corresponding to token NODBCS
/// Returns `None` if there is no child corresponding to token NODBCS
fn NODBCS(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NODBCS, 0)
}
/// Retrieves first TerminalNode corresponding to token NODEBUG
/// Returns `None` if there is no child corresponding to token NODEBUG
fn NODEBUG(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NODEBUG, 0)
}
/// Retrieves first TerminalNode corresponding to token NODECK
/// Returns `None` if there is no child corresponding to token NODECK
fn NODECK(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NODECK, 0)
}
/// Retrieves first TerminalNode corresponding to token NOD
/// Returns `None` if there is no child corresponding to token NOD
fn NOD(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOD, 0)
}
/// Retrieves first TerminalNode corresponding to token NODLL
/// Returns `None` if there is no child corresponding to token NODLL
fn NODLL(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NODLL, 0)
}
/// Retrieves first TerminalNode corresponding to token NODE
/// Returns `None` if there is no child corresponding to token NODE
fn NODE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NODE, 0)
}
/// Retrieves first TerminalNode corresponding to token NODUMP
/// Returns `None` if there is no child corresponding to token NODUMP
fn NODUMP(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NODUMP, 0)
}
/// Retrieves first TerminalNode corresponding to token NODU
/// Returns `None` if there is no child corresponding to token NODU
fn NODU(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NODU, 0)
}
/// Retrieves first TerminalNode corresponding to token NODIAGTRUNC
/// Returns `None` if there is no child corresponding to token NODIAGTRUNC
fn NODIAGTRUNC(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NODIAGTRUNC, 0)
}
/// Retrieves first TerminalNode corresponding to token NODTR
/// Returns `None` if there is no child corresponding to token NODTR
fn NODTR(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NODTR, 0)
}
/// Retrieves first TerminalNode corresponding to token NODYNAM
/// Returns `None` if there is no child corresponding to token NODYNAM
fn NODYNAM(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NODYNAM, 0)
}
/// Retrieves first TerminalNode corresponding to token NODYN
/// Returns `None` if there is no child corresponding to token NODYN
fn NODYN(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NODYN, 0)
}
/// Retrieves first TerminalNode corresponding to token NOEDF
/// Returns `None` if there is no child corresponding to token NOEDF
fn NOEDF(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOEDF, 0)
}
/// Retrieves first TerminalNode corresponding to token NOEPILOG
/// Returns `None` if there is no child corresponding to token NOEPILOG
fn NOEPILOG(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOEPILOG, 0)
}
/// Retrieves first TerminalNode corresponding to token NOEXIT
/// Returns `None` if there is no child corresponding to token NOEXIT
fn NOEXIT(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOEXIT, 0)
}
/// Retrieves first TerminalNode corresponding to token NOEXPORTALL
/// Returns `None` if there is no child corresponding to token NOEXPORTALL
fn NOEXPORTALL(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOEXPORTALL, 0)
}
/// Retrieves first TerminalNode corresponding to token NOEXP
/// Returns `None` if there is no child corresponding to token NOEXP
fn NOEXP(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOEXP, 0)
}
/// Retrieves first TerminalNode corresponding to token NOFASTSRT
/// Returns `None` if there is no child corresponding to token NOFASTSRT
fn NOFASTSRT(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOFASTSRT, 0)
}
/// Retrieves first TerminalNode corresponding to token NOFSRT
/// Returns `None` if there is no child corresponding to token NOFSRT
fn NOFSRT(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOFSRT, 0)
}
/// Retrieves first TerminalNode corresponding to token NOFEPI
/// Returns `None` if there is no child corresponding to token NOFEPI
fn NOFEPI(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOFEPI, 0)
}
/// Retrieves first TerminalNode corresponding to token NOF
/// Returns `None` if there is no child corresponding to token NOF
fn NOF(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOF, 0)
}
/// Retrieves first TerminalNode corresponding to token NOFLAGMIG
/// Returns `None` if there is no child corresponding to token NOFLAGMIG
fn NOFLAGMIG(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOFLAGMIG, 0)
}
/// Retrieves first TerminalNode corresponding to token NOFLAGSTD
/// Returns `None` if there is no child corresponding to token NOFLAGSTD
fn NOFLAGSTD(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOFLAGSTD, 0)
}
/// Retrieves first TerminalNode corresponding to token NOGRAPHIC
/// Returns `None` if there is no child corresponding to token NOGRAPHIC
fn NOGRAPHIC(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOGRAPHIC, 0)
}
/// Retrieves first TerminalNode corresponding to token NOLENGTH
/// Returns `None` if there is no child corresponding to token NOLENGTH
fn NOLENGTH(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOLENGTH, 0)
}
/// Retrieves first TerminalNode corresponding to token NOLIB
/// Returns `None` if there is no child corresponding to token NOLIB
fn NOLIB(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOLIB, 0)
}
/// Retrieves first TerminalNode corresponding to token NOLINKAGE
/// Returns `None` if there is no child corresponding to token NOLINKAGE
fn NOLINKAGE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOLINKAGE, 0)
}
/// Retrieves first TerminalNode corresponding to token NOLIST
/// Returns `None` if there is no child corresponding to token NOLIST
fn NOLIST(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOLIST, 0)
}
/// Retrieves first TerminalNode corresponding to token NOMAP
/// Returns `None` if there is no child corresponding to token NOMAP
fn NOMAP(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOMAP, 0)
}
/// Retrieves first TerminalNode corresponding to token NOMDECK
/// Returns `None` if there is no child corresponding to token NOMDECK
fn NOMDECK(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOMDECK, 0)
}
/// Retrieves first TerminalNode corresponding to token NOMD
/// Returns `None` if there is no child corresponding to token NOMD
fn NOMD(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOMD, 0)
}
/// Retrieves first TerminalNode corresponding to token NONAME
/// Returns `None` if there is no child corresponding to token NONAME
fn NONAME(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NONAME, 0)
}
/// Retrieves first TerminalNode corresponding to token NONUMBER
/// Returns `None` if there is no child corresponding to token NONUMBER
fn NONUMBER(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NONUMBER, 0)
}
/// Retrieves first TerminalNode corresponding to token NONUM
/// Returns `None` if there is no child corresponding to token NONUM
fn NONUM(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NONUM, 0)
}
/// Retrieves first TerminalNode corresponding to token NOOBJECT
/// Returns `None` if there is no child corresponding to token NOOBJECT
fn NOOBJECT(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOOBJECT, 0)
}
/// Retrieves first TerminalNode corresponding to token NOOBJ
/// Returns `None` if there is no child corresponding to token NOOBJ
fn NOOBJ(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOOBJ, 0)
}
/// Retrieves first TerminalNode corresponding to token NOOFFSET
/// Returns `None` if there is no child corresponding to token NOOFFSET
fn NOOFFSET(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOOFFSET, 0)
}
/// Retrieves first TerminalNode corresponding to token NOOFF
/// Returns `None` if there is no child corresponding to token NOOFF
fn NOOFF(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOOFF, 0)
}
/// Retrieves first TerminalNode corresponding to token NOOPSEQUENCE
/// Returns `None` if there is no child corresponding to token NOOPSEQUENCE
fn NOOPSEQUENCE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOOPSEQUENCE, 0)
}
/// Retrieves first TerminalNode corresponding to token NOOPTIMIZE
/// Returns `None` if there is no child corresponding to token NOOPTIMIZE
fn NOOPTIMIZE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOOPTIMIZE, 0)
}
/// Retrieves first TerminalNode corresponding to token NOOPT
/// Returns `None` if there is no child corresponding to token NOOPT
fn NOOPT(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOOPT, 0)
}
/// Retrieves first TerminalNode corresponding to token NOOPTIONS
/// Returns `None` if there is no child corresponding to token NOOPTIONS
fn NOOPTIONS(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOOPTIONS, 0)
}
/// Retrieves first TerminalNode corresponding to token NOP
/// Returns `None` if there is no child corresponding to token NOP
fn NOP(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOP, 0)
}
/// Retrieves first TerminalNode corresponding to token NOPROLOG
/// Returns `None` if there is no child corresponding to token NOPROLOG
fn NOPROLOG(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOPROLOG, 0)
}
/// Retrieves first TerminalNode corresponding to token NORENT
/// Returns `None` if there is no child corresponding to token NORENT
fn NORENT(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NORENT, 0)
}
/// Retrieves first TerminalNode corresponding to token NOSEQUENCE
/// Returns `None` if there is no child corresponding to token NOSEQUENCE
fn NOSEQUENCE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOSEQUENCE, 0)
}
/// Retrieves first TerminalNode corresponding to token NOSEQ
/// Returns `None` if there is no child corresponding to token NOSEQ
fn NOSEQ(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOSEQ, 0)
}
/// Retrieves first TerminalNode corresponding to token NOSOURCE
/// Returns `None` if there is no child corresponding to token NOSOURCE
fn NOSOURCE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOSOURCE, 0)
}
/// Retrieves first TerminalNode corresponding to token NOS
/// Returns `None` if there is no child corresponding to token NOS
fn NOS(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOS, 0)
}
/// Retrieves first TerminalNode corresponding to token NOSPIE
/// Returns `None` if there is no child corresponding to token NOSPIE
fn NOSPIE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOSPIE, 0)
}
/// Retrieves first TerminalNode corresponding to token NOSQL
/// Returns `None` if there is no child corresponding to token NOSQL
fn NOSQL(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOSQL, 0)
}
/// Retrieves first TerminalNode corresponding to token NOSQLCCSID
/// Returns `None` if there is no child corresponding to token NOSQLCCSID
fn NOSQLCCSID(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOSQLCCSID, 0)
}
/// Retrieves first TerminalNode corresponding to token NOSQLC
/// Returns `None` if there is no child corresponding to token NOSQLC
fn NOSQLC(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOSQLC, 0)
}
/// Retrieves first TerminalNode corresponding to token NOSSRANGE
/// Returns `None` if there is no child corresponding to token NOSSRANGE
fn NOSSRANGE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOSSRANGE, 0)
}
/// Retrieves first TerminalNode corresponding to token NOSSR
/// Returns `None` if there is no child corresponding to token NOSSR
fn NOSSR(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOSSR, 0)
}
/// Retrieves first TerminalNode corresponding to token NOSTDTRUNC
/// Returns `None` if there is no child corresponding to token NOSTDTRUNC
fn NOSTDTRUNC(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOSTDTRUNC, 0)
}
/// Retrieves first TerminalNode corresponding to token NOTERMINAL
/// Returns `None` if there is no child corresponding to token NOTERMINAL
fn NOTERMINAL(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOTERMINAL, 0)
}
/// Retrieves first TerminalNode corresponding to token NOTERM
/// Returns `None` if there is no child corresponding to token NOTERM
fn NOTERM(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOTERM, 0)
}
/// Retrieves first TerminalNode corresponding to token NOTEST
/// Returns `None` if there is no child corresponding to token NOTEST
fn NOTEST(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOTEST, 0)
}
/// Retrieves first TerminalNode corresponding to token NOTHREAD
/// Returns `None` if there is no child corresponding to token NOTHREAD
fn NOTHREAD(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOTHREAD, 0)
}
/// Retrieves first TerminalNode corresponding to token NOVBREF
/// Returns `None` if there is no child corresponding to token NOVBREF
fn NOVBREF(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOVBREF, 0)
}
/// Retrieves first TerminalNode corresponding to token NOWORD
/// Returns `None` if there is no child corresponding to token NOWORD
fn NOWORD(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOWORD, 0)
}
/// Retrieves first TerminalNode corresponding to token NOWD
/// Returns `None` if there is no child corresponding to token NOWD
fn NOWD(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOWD, 0)
}
/// Retrieves first TerminalNode corresponding to token NSEQ
/// Returns `None` if there is no child corresponding to token NSEQ
fn NSEQ(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NSEQ, 0)
}
/// Retrieves first TerminalNode corresponding to token NSYMBOL
/// Returns `None` if there is no child corresponding to token NSYMBOL
fn NSYMBOL(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NSYMBOL, 0)
}
/// Retrieves first TerminalNode corresponding to token NS
/// Returns `None` if there is no child corresponding to token NS
fn NS(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NS, 0)
}
/// Retrieves first TerminalNode corresponding to token NATIONAL
/// Returns `None` if there is no child corresponding to token NATIONAL
fn NATIONAL(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NATIONAL, 0)
}
/// Retrieves first TerminalNode corresponding to token NAT
/// Returns `None` if there is no child corresponding to token NAT
fn NAT(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NAT, 0)
}
/// Retrieves first TerminalNode corresponding to token NOXREF
/// Returns `None` if there is no child corresponding to token NOXREF
fn NOXREF(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOXREF, 0)
}
/// Retrieves first TerminalNode corresponding to token NOX
/// Returns `None` if there is no child corresponding to token NOX
fn NOX(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOX, 0)
}
/// Retrieves first TerminalNode corresponding to token NOZWB
/// Returns `None` if there is no child corresponding to token NOZWB
fn NOZWB(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOZWB, 0)
}
/// Retrieves first TerminalNode corresponding to token NUMBER
/// Returns `None` if there is no child corresponding to token NUMBER
fn NUMBER(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NUMBER, 0)
}
/// Retrieves first TerminalNode corresponding to token NUM
/// Returns `None` if there is no child corresponding to token NUM
fn NUM(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NUM, 0)
}
/// Retrieves first TerminalNode corresponding to token NUMPROC
/// Returns `None` if there is no child corresponding to token NUMPROC
fn NUMPROC(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NUMPROC, 0)
}
/// Retrieves first TerminalNode corresponding to token MIG
/// Returns `None` if there is no child corresponding to token MIG
fn MIG(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_MIG, 0)
}
/// Retrieves first TerminalNode corresponding to token NOPFD
/// Returns `None` if there is no child corresponding to token NOPFD
fn NOPFD(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOPFD, 0)
}
/// Retrieves first TerminalNode corresponding to token PFD
/// Returns `None` if there is no child corresponding to token PFD
fn PFD(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_PFD, 0)
}
/// Retrieves first TerminalNode corresponding to token OBJECT
/// Returns `None` if there is no child corresponding to token OBJECT
fn OBJECT(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_OBJECT, 0)
}
/// Retrieves first TerminalNode corresponding to token OBJ
/// Returns `None` if there is no child corresponding to token OBJ
fn OBJ(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_OBJ, 0)
}
/// Retrieves first TerminalNode corresponding to token OFFSET
/// Returns `None` if there is no child corresponding to token OFFSET
fn OFFSET(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_OFFSET, 0)
}
/// Retrieves first TerminalNode corresponding to token OFF
/// Returns `None` if there is no child corresponding to token OFF
fn OFF(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_OFF, 0)
}
/// Retrieves first TerminalNode corresponding to token OPMARGINS
/// Returns `None` if there is no child corresponding to token OPMARGINS
fn OPMARGINS(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_OPMARGINS, 0)
}
/// Retrieves first TerminalNode corresponding to token OPSEQUENCE
/// Returns `None` if there is no child corresponding to token OPSEQUENCE
fn OPSEQUENCE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_OPSEQUENCE, 0)
}
/// Retrieves first TerminalNode corresponding to token OPTIMIZE
/// Returns `None` if there is no child corresponding to token OPTIMIZE
fn OPTIMIZE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_OPTIMIZE, 0)
}
/// Retrieves first TerminalNode corresponding to token OPT
/// Returns `None` if there is no child corresponding to token OPT
fn OPT(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_OPT, 0)
}
/// Retrieves first TerminalNode corresponding to token FULL
/// Returns `None` if there is no child corresponding to token FULL
fn FULL(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_FULL, 0)
}
/// Retrieves first TerminalNode corresponding to token STD
/// Returns `None` if there is no child corresponding to token STD
fn STD(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_STD, 0)
}
/// Retrieves first TerminalNode corresponding to token OPTFILE
/// Returns `None` if there is no child corresponding to token OPTFILE
fn OPTFILE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_OPTFILE, 0)
}
/// Retrieves first TerminalNode corresponding to token OPTIONS
/// Returns `None` if there is no child corresponding to token OPTIONS
fn OPTIONS(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_OPTIONS, 0)
}
/// Retrieves first TerminalNode corresponding to token OP
/// Returns `None` if there is no child corresponding to token OP
fn OP(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_OP, 0)
}
fn cobolWord(&self) -> Option<Rc<CobolWordContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
/// Retrieves first TerminalNode corresponding to token OUTDD
/// Returns `None` if there is no child corresponding to token OUTDD
fn OUTDD(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_OUTDD, 0)
}
/// Retrieves first TerminalNode corresponding to token OUT
/// Returns `None` if there is no child corresponding to token OUT
fn OUT(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_OUT, 0)
}
/// Retrieves first TerminalNode corresponding to token PGMNAME
/// Returns `None` if there is no child corresponding to token PGMNAME
fn PGMNAME(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_PGMNAME, 0)
}
/// Retrieves first TerminalNode corresponding to token PGMN
/// Returns `None` if there is no child corresponding to token PGMN
fn PGMN(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_PGMN, 0)
}
/// Retrieves first TerminalNode corresponding to token CO
/// Returns `None` if there is no child corresponding to token CO
fn CO(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_CO, 0)
}
/// Retrieves first TerminalNode corresponding to token LM
/// Returns `None` if there is no child corresponding to token LM
fn LM(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_LM, 0)
}
/// Retrieves first TerminalNode corresponding to token LONGMIXED
/// Returns `None` if there is no child corresponding to token LONGMIXED
fn LONGMIXED(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_LONGMIXED, 0)
}
/// Retrieves first TerminalNode corresponding to token LONGUPPER
/// Returns `None` if there is no child corresponding to token LONGUPPER
fn LONGUPPER(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_LONGUPPER, 0)
}
/// Retrieves first TerminalNode corresponding to token LU
/// Returns `None` if there is no child corresponding to token LU
fn LU(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_LU, 0)
}
/// Retrieves first TerminalNode corresponding to token MIXED
/// Returns `None` if there is no child corresponding to token MIXED
fn MIXED(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_MIXED, 0)
}
/// Retrieves first TerminalNode corresponding to token UPPER
/// Returns `None` if there is no child corresponding to token UPPER
fn UPPER(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_UPPER, 0)
}
/// Retrieves first TerminalNode corresponding to token PROLOG
/// Returns `None` if there is no child corresponding to token PROLOG
fn PROLOG(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_PROLOG, 0)
}
/// Retrieves first TerminalNode corresponding to token QUOTE
/// Returns `None` if there is no child corresponding to token QUOTE
fn QUOTE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_QUOTE, 0)
}
/// Retrieves first TerminalNode corresponding to token Q_CHAR
/// Returns `None` if there is no child corresponding to token Q_CHAR
fn Q_CHAR(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_Q_CHAR, 0)
}
/// Retrieves first TerminalNode corresponding to token RENT
/// Returns `None` if there is no child corresponding to token RENT
fn RENT(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_RENT, 0)
}
/// Retrieves first TerminalNode corresponding to token RMODE
/// Returns `None` if there is no child corresponding to token RMODE
fn RMODE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_RMODE, 0)
}
/// Retrieves first TerminalNode corresponding to token ANY
/// Returns `None` if there is no child corresponding to token ANY
fn ANY(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_ANY, 0)
}
/// Retrieves first TerminalNode corresponding to token AUTO
/// Returns `None` if there is no child corresponding to token AUTO
fn AUTO(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_AUTO, 0)
}
/// Retrieves first TerminalNode corresponding to token SEQUENCE
/// Returns `None` if there is no child corresponding to token SEQUENCE
fn SEQUENCE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_SEQUENCE, 0)
}
/// Retrieves first TerminalNode corresponding to token SEQ
/// Returns `None` if there is no child corresponding to token SEQ
fn SEQ(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_SEQ, 0)
}
/// Retrieves first TerminalNode corresponding to token SIZE
/// Returns `None` if there is no child corresponding to token SIZE
fn SIZE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_SIZE, 0)
}
/// Retrieves first TerminalNode corresponding to token SZ
/// Returns `None` if there is no child corresponding to token SZ
fn SZ(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_SZ, 0)
}
/// Retrieves first TerminalNode corresponding to token MAX
/// Returns `None` if there is no child corresponding to token MAX
fn MAX(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_MAX, 0)
}
/// Retrieves first TerminalNode corresponding to token SOURCE
/// Returns `None` if there is no child corresponding to token SOURCE
fn SOURCE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_SOURCE, 0)
}
/// Retrieves first TerminalNode corresponding to token SP
/// Returns `None` if there is no child corresponding to token SP
fn SP(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_SP, 0)
}
/// Retrieves first TerminalNode corresponding to token SPACE
/// Returns `None` if there is no child corresponding to token SPACE
fn SPACE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_SPACE, 0)
}
/// Retrieves first TerminalNode corresponding to token SPIE
/// Returns `None` if there is no child corresponding to token SPIE
fn SPIE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_SPIE, 0)
}
/// Retrieves first TerminalNode corresponding to token SQL
/// Returns `None` if there is no child corresponding to token SQL
fn SQL(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_SQL, 0)
}
/// Retrieves first TerminalNode corresponding to token SQLCCSID
/// Returns `None` if there is no child corresponding to token SQLCCSID
fn SQLCCSID(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_SQLCCSID, 0)
}
/// Retrieves first TerminalNode corresponding to token SQLC
/// Returns `None` if there is no child corresponding to token SQLC
fn SQLC(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_SQLC, 0)
}
/// Retrieves first TerminalNode corresponding to token SSRANGE
/// Returns `None` if there is no child corresponding to token SSRANGE
fn SSRANGE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_SSRANGE, 0)
}
/// Retrieves first TerminalNode corresponding to token SSR
/// Returns `None` if there is no child corresponding to token SSR
fn SSR(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_SSR, 0)
}
/// Retrieves first TerminalNode corresponding to token SYSEIB
/// Returns `None` if there is no child corresponding to token SYSEIB
fn SYSEIB(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_SYSEIB, 0)
}
/// Retrieves first TerminalNode corresponding to token TERMINAL
/// Returns `None` if there is no child corresponding to token TERMINAL
fn TERMINAL(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_TERMINAL, 0)
}
/// Retrieves first TerminalNode corresponding to token TERM
/// Returns `None` if there is no child corresponding to token TERM
fn TERM(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_TERM, 0)
}
/// Retrieves first TerminalNode corresponding to token TEST
/// Returns `None` if there is no child corresponding to token TEST
fn TEST(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_TEST, 0)
}
/// Retrieves first TerminalNode corresponding to token HOOK
/// Returns `None` if there is no child corresponding to token HOOK
fn HOOK(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_HOOK, 0)
}
/// Retrieves first TerminalNode corresponding to token NOHOOK
/// Returns `None` if there is no child corresponding to token NOHOOK
fn NOHOOK(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOHOOK, 0)
}
/// Retrieves first TerminalNode corresponding to token SEP
/// Returns `None` if there is no child corresponding to token SEP
fn SEP(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_SEP, 0)
}
/// Retrieves first TerminalNode corresponding to token SEPARATE
/// Returns `None` if there is no child corresponding to token SEPARATE
fn SEPARATE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_SEPARATE, 0)
}
/// Retrieves first TerminalNode corresponding to token NOSEP
/// Returns `None` if there is no child corresponding to token NOSEP
fn NOSEP(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOSEP, 0)
}
/// Retrieves first TerminalNode corresponding to token NOSEPARATE
/// Returns `None` if there is no child corresponding to token NOSEPARATE
fn NOSEPARATE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOSEPARATE, 0)
}
/// Retrieves first TerminalNode corresponding to token EJPD
/// Returns `None` if there is no child corresponding to token EJPD
fn EJPD(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_EJPD, 0)
}
/// Retrieves first TerminalNode corresponding to token NOEJPD
/// Returns `None` if there is no child corresponding to token NOEJPD
fn NOEJPD(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOEJPD, 0)
}
/// Retrieves first TerminalNode corresponding to token THREAD
/// Returns `None` if there is no child corresponding to token THREAD
fn THREAD(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_THREAD, 0)
}
/// Retrieves first TerminalNode corresponding to token TRUNC
/// Returns `None` if there is no child corresponding to token TRUNC
fn TRUNC(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_TRUNC, 0)
}
/// Retrieves first TerminalNode corresponding to token BIN
/// Returns `None` if there is no child corresponding to token BIN
fn BIN(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_BIN, 0)
}
/// Retrieves first TerminalNode corresponding to token VBREF
/// Returns `None` if there is no child corresponding to token VBREF
fn VBREF(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_VBREF, 0)
}
/// Retrieves first TerminalNode corresponding to token WORD
/// Returns `None` if there is no child corresponding to token WORD
fn WORD(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_WORD, 0)
}
/// Retrieves first TerminalNode corresponding to token WD
/// Returns `None` if there is no child corresponding to token WD
fn WD(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_WD, 0)
}
/// Retrieves first TerminalNode corresponding to token XMLPARSE
/// Returns `None` if there is no child corresponding to token XMLPARSE
fn XMLPARSE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_XMLPARSE, 0)
}
/// Retrieves first TerminalNode corresponding to token XP
/// Returns `None` if there is no child corresponding to token XP
fn XP(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_XP, 0)
}
/// Retrieves first TerminalNode corresponding to token XMLSS
/// Returns `None` if there is no child corresponding to token XMLSS
fn XMLSS(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_XMLSS, 0)
}
/// Retrieves first TerminalNode corresponding to token X_CHAR
/// Returns `None` if there is no child corresponding to token X_CHAR
fn X_CHAR(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_X_CHAR, 0)
}
/// Retrieves first TerminalNode corresponding to token XREF
/// Returns `None` if there is no child corresponding to token XREF
fn XREF(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_XREF, 0)
}
/// Retrieves first TerminalNode corresponding to token SHORT
/// Returns `None` if there is no child corresponding to token SHORT
fn SHORT(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_SHORT, 0)
}
/// Retrieves first TerminalNode corresponding to token YEARWINDOW
/// Returns `None` if there is no child corresponding to token YEARWINDOW
fn YEARWINDOW(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_YEARWINDOW, 0)
}
/// Retrieves first TerminalNode corresponding to token YW
/// Returns `None` if there is no child corresponding to token YW
fn YW(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_YW, 0)
}
/// Retrieves first TerminalNode corresponding to token ZWB
/// Returns `None` if there is no child corresponding to token ZWB
fn ZWB(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_ZWB, 0)
}

}

impl<'input> CompilerOptionContextAttrs<'input> for CompilerOptionContext<'input>{}

impl<'input, I> CobolPreprocessorParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	pub fn compilerOption(&mut self,)
	-> Result<Rc<CompilerOptionContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = CompilerOptionContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 6, RULE_compilerOption);
        let mut _localctx: Rc<CompilerOptionContextAll> = _localctx;
		let mut _la: i32 = -1;
		let result: Result<(), ANTLRError> = (|| {

			recog.base.set_state(445);
			recog.err_handler.sync(&mut recog.base)?;
			match  recog.interpreter.adaptive_predict(32,&mut recog.base)? {
				1 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 1)?;
					recog.base.enter_outer_alt(None, 1)?;
					{
					recog.base.set_state(103);
					recog.base.match_token(CobolPreprocessor_ADATA,&mut recog.err_handler)?;

					}
				}
			,
				2 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 2)?;
					recog.base.enter_outer_alt(None, 2)?;
					{
					recog.base.set_state(104);
					recog.base.match_token(CobolPreprocessor_ADV,&mut recog.err_handler)?;

					}
				}
			,
				3 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 3)?;
					recog.base.enter_outer_alt(None, 3)?;
					{
					recog.base.set_state(105);
					recog.base.match_token(CobolPreprocessor_APOST,&mut recog.err_handler)?;

					}
				}
			,
				4 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 4)?;
					recog.base.enter_outer_alt(None, 4)?;
					{
					recog.base.set_state(106);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_AR || _la==CobolPreprocessor_ARITH) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					recog.base.set_state(107);
					recog.base.match_token(CobolPreprocessor_LPARENCHAR,&mut recog.err_handler)?;

					recog.base.set_state(108);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_COMPAT || _la==CobolPreprocessor_EXTEND || _la==CobolPreprocessor_C_CHAR || _la==CobolPreprocessor_E_CHAR) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					recog.base.set_state(109);
					recog.base.match_token(CobolPreprocessor_RPARENCHAR,&mut recog.err_handler)?;

					}
				}
			,
				5 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 5)?;
					recog.base.enter_outer_alt(None, 5)?;
					{
					recog.base.set_state(110);
					recog.base.match_token(CobolPreprocessor_AWO,&mut recog.err_handler)?;

					}
				}
			,
				6 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 6)?;
					recog.base.enter_outer_alt(None, 6)?;
					{
					recog.base.set_state(111);
					recog.base.match_token(CobolPreprocessor_BLOCK0,&mut recog.err_handler)?;

					}
				}
			,
				7 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 7)?;
					recog.base.enter_outer_alt(None, 7)?;
					{
					recog.base.set_state(112);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_BUF || _la==CobolPreprocessor_BUFSIZE) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					recog.base.set_state(113);
					recog.base.match_token(CobolPreprocessor_LPARENCHAR,&mut recog.err_handler)?;

					/*InvokeRule literal*/
					recog.base.set_state(114);
					recog.literal()?;

					recog.base.set_state(115);
					recog.base.match_token(CobolPreprocessor_RPARENCHAR,&mut recog.err_handler)?;

					}
				}
			,
				8 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 8)?;
					recog.base.enter_outer_alt(None, 8)?;
					{
					recog.base.set_state(117);
					recog.base.match_token(CobolPreprocessor_CBLCARD,&mut recog.err_handler)?;

					}
				}
			,
				9 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 9)?;
					recog.base.enter_outer_alt(None, 9)?;
					{
					recog.base.set_state(118);
					recog.base.match_token(CobolPreprocessor_CICS,&mut recog.err_handler)?;

					recog.base.set_state(123);
					recog.err_handler.sync(&mut recog.base)?;
					match  recog.interpreter.adaptive_predict(7,&mut recog.base)? {
						x if x == 1=>{
							{
							recog.base.set_state(119);
							recog.base.match_token(CobolPreprocessor_LPARENCHAR,&mut recog.err_handler)?;

							/*InvokeRule literal*/
							recog.base.set_state(120);
							recog.literal()?;

							recog.base.set_state(121);
							recog.base.match_token(CobolPreprocessor_RPARENCHAR,&mut recog.err_handler)?;

							}
						}

						_ => {}
					}
					}
				}
			,
				10 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 10)?;
					recog.base.enter_outer_alt(None, 10)?;
					{
					recog.base.set_state(125);
					recog.base.match_token(CobolPreprocessor_COBOL2,&mut recog.err_handler)?;

					}
				}
			,
				11 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 11)?;
					recog.base.enter_outer_alt(None, 11)?;
					{
					recog.base.set_state(126);
					recog.base.match_token(CobolPreprocessor_COBOL3,&mut recog.err_handler)?;

					}
				}
			,
				12 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 12)?;
					recog.base.enter_outer_alt(None, 12)?;
					{
					recog.base.set_state(127);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_CODEPAGE || _la==CobolPreprocessor_CP) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					recog.base.set_state(128);
					recog.base.match_token(CobolPreprocessor_LPARENCHAR,&mut recog.err_handler)?;

					/*InvokeRule literal*/
					recog.base.set_state(129);
					recog.literal()?;

					recog.base.set_state(130);
					recog.base.match_token(CobolPreprocessor_RPARENCHAR,&mut recog.err_handler)?;

					}
				}
			,
				13 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 13)?;
					recog.base.enter_outer_alt(None, 13)?;
					{
					recog.base.set_state(132);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_COMPILE || _la==CobolPreprocessor_C_CHAR) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					}
				}
			,
				14 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 14)?;
					recog.base.enter_outer_alt(None, 14)?;
					{
					recog.base.set_state(133);
					recog.base.match_token(CobolPreprocessor_CPP,&mut recog.err_handler)?;

					}
				}
			,
				15 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 15)?;
					recog.base.enter_outer_alt(None, 15)?;
					{
					recog.base.set_state(134);
					recog.base.match_token(CobolPreprocessor_CPSM,&mut recog.err_handler)?;

					}
				}
			,
				16 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 16)?;
					recog.base.enter_outer_alt(None, 16)?;
					{
					recog.base.set_state(135);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_CURR || _la==CobolPreprocessor_CURRENCY) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					recog.base.set_state(136);
					recog.base.match_token(CobolPreprocessor_LPARENCHAR,&mut recog.err_handler)?;

					/*InvokeRule literal*/
					recog.base.set_state(137);
					recog.literal()?;

					recog.base.set_state(138);
					recog.base.match_token(CobolPreprocessor_RPARENCHAR,&mut recog.err_handler)?;

					}
				}
			,
				17 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 17)?;
					recog.base.enter_outer_alt(None, 17)?;
					{
					recog.base.set_state(140);
					recog.base.match_token(CobolPreprocessor_DATA,&mut recog.err_handler)?;

					recog.base.set_state(141);
					recog.base.match_token(CobolPreprocessor_LPARENCHAR,&mut recog.err_handler)?;

					/*InvokeRule literal*/
					recog.base.set_state(142);
					recog.literal()?;

					recog.base.set_state(143);
					recog.base.match_token(CobolPreprocessor_RPARENCHAR,&mut recog.err_handler)?;

					}
				}
			,
				18 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 18)?;
					recog.base.enter_outer_alt(None, 18)?;
					{
					recog.base.set_state(145);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_DATEPROC || _la==CobolPreprocessor_DP) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					recog.base.set_state(157);
					recog.err_handler.sync(&mut recog.base)?;
					match  recog.interpreter.adaptive_predict(11,&mut recog.base)? {
						x if x == 1=>{
							{
							recog.base.set_state(146);
							recog.base.match_token(CobolPreprocessor_LPARENCHAR,&mut recog.err_handler)?;

							recog.base.set_state(148);
							recog.err_handler.sync(&mut recog.base)?;
							_la = recog.base.input.la(1);
							if _la==CobolPreprocessor_FLAG || _la==CobolPreprocessor_NOFLAG {
								{
								recog.base.set_state(147);
								_la = recog.base.input.la(1);
								if { !(_la==CobolPreprocessor_FLAG || _la==CobolPreprocessor_NOFLAG) } {
									recog.err_handler.recover_inline(&mut recog.base)?;

								}
								else {
									if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
									recog.err_handler.report_match(&mut recog.base);
									recog.base.consume(&mut recog.err_handler);
								}
								}
							}

							recog.base.set_state(151);
							recog.err_handler.sync(&mut recog.base)?;
							_la = recog.base.input.la(1);
							if _la==CobolPreprocessor_COMMACHAR {
								{
								recog.base.set_state(150);
								recog.base.match_token(CobolPreprocessor_COMMACHAR,&mut recog.err_handler)?;

								}
							}

							recog.base.set_state(154);
							recog.err_handler.sync(&mut recog.base)?;
							_la = recog.base.input.la(1);
							if _la==CobolPreprocessor_NOTRIG || _la==CobolPreprocessor_TRIG {
								{
								recog.base.set_state(153);
								_la = recog.base.input.la(1);
								if { !(_la==CobolPreprocessor_NOTRIG || _la==CobolPreprocessor_TRIG) } {
									recog.err_handler.recover_inline(&mut recog.base)?;

								}
								else {
									if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
									recog.err_handler.report_match(&mut recog.base);
									recog.base.consume(&mut recog.err_handler);
								}
								}
							}

							recog.base.set_state(156);
							recog.base.match_token(CobolPreprocessor_RPARENCHAR,&mut recog.err_handler)?;

							}
						}

						_ => {}
					}
					}
				}
			,
				19 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 19)?;
					recog.base.enter_outer_alt(None, 19)?;
					{
					recog.base.set_state(159);
					recog.base.match_token(CobolPreprocessor_DBCS,&mut recog.err_handler)?;

					}
				}
			,
				20 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 20)?;
					recog.base.enter_outer_alt(None, 20)?;
					{
					recog.base.set_state(160);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_DECK || _la==CobolPreprocessor_D_CHAR) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					}
				}
			,
				21 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 21)?;
					recog.base.enter_outer_alt(None, 21)?;
					{
					recog.base.set_state(161);
					recog.base.match_token(CobolPreprocessor_DEBUG,&mut recog.err_handler)?;

					}
				}
			,
				22 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 22)?;
					recog.base.enter_outer_alt(None, 22)?;
					{
					recog.base.set_state(162);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_DIAGTRUNC || _la==CobolPreprocessor_DTR) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					}
				}
			,
				23 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 23)?;
					recog.base.enter_outer_alt(None, 23)?;
					{
					recog.base.set_state(163);
					recog.base.match_token(CobolPreprocessor_DLL,&mut recog.err_handler)?;

					}
				}
			,
				24 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 24)?;
					recog.base.enter_outer_alt(None, 24)?;
					{
					recog.base.set_state(164);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_DU || _la==CobolPreprocessor_DUMP) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					}
				}
			,
				25 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 25)?;
					recog.base.enter_outer_alt(None, 25)?;
					{
					recog.base.set_state(165);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_DYN || _la==CobolPreprocessor_DYNAM) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					}
				}
			,
				26 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 26)?;
					recog.base.enter_outer_alt(None, 26)?;
					{
					recog.base.set_state(166);
					recog.base.match_token(CobolPreprocessor_EDF,&mut recog.err_handler)?;

					}
				}
			,
				27 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 27)?;
					recog.base.enter_outer_alt(None, 27)?;
					{
					recog.base.set_state(167);
					recog.base.match_token(CobolPreprocessor_EPILOG,&mut recog.err_handler)?;

					}
				}
			,
				28 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 28)?;
					recog.base.enter_outer_alt(None, 28)?;
					{
					recog.base.set_state(168);
					recog.base.match_token(CobolPreprocessor_EXIT,&mut recog.err_handler)?;

					}
				}
			,
				29 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 29)?;
					recog.base.enter_outer_alt(None, 29)?;
					{
					recog.base.set_state(169);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_EXP || _la==CobolPreprocessor_EXPORTALL) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					}
				}
			,
				30 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 30)?;
					recog.base.enter_outer_alt(None, 30)?;
					{
					recog.base.set_state(170);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_FASTSRT || _la==CobolPreprocessor_FSRT) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					}
				}
			,
				31 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 31)?;
					recog.base.enter_outer_alt(None, 31)?;
					{
					recog.base.set_state(171);
					recog.base.match_token(CobolPreprocessor_FEPI,&mut recog.err_handler)?;

					}
				}
			,
				32 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 32)?;
					recog.base.enter_outer_alt(None, 32)?;
					{
					recog.base.set_state(172);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_FLAG || _la==CobolPreprocessor_F_CHAR) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					recog.base.set_state(173);
					recog.base.match_token(CobolPreprocessor_LPARENCHAR,&mut recog.err_handler)?;

					recog.base.set_state(174);
					_la = recog.base.input.la(1);
					if { !(((((_la - 270)) & !0x3f) == 0 && ((1usize << (_la - 270)) & 905) != 0)) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					recog.base.set_state(177);
					recog.err_handler.sync(&mut recog.base)?;
					_la = recog.base.input.la(1);
					if _la==CobolPreprocessor_COMMACHAR {
						{
						recog.base.set_state(175);
						recog.base.match_token(CobolPreprocessor_COMMACHAR,&mut recog.err_handler)?;

						recog.base.set_state(176);
						_la = recog.base.input.la(1);
						if { !(((((_la - 270)) & !0x3f) == 0 && ((1usize << (_la - 270)) & 905) != 0)) } {
							recog.err_handler.recover_inline(&mut recog.base)?;

						}
						else {
							if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
							recog.err_handler.report_match(&mut recog.base);
							recog.base.consume(&mut recog.err_handler);
						}
						}
					}

					recog.base.set_state(179);
					recog.base.match_token(CobolPreprocessor_RPARENCHAR,&mut recog.err_handler)?;

					}
				}
			,
				33 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 33)?;
					recog.base.enter_outer_alt(None, 33)?;
					{
					recog.base.set_state(180);
					recog.base.match_token(CobolPreprocessor_FLAGSTD,&mut recog.err_handler)?;

					recog.base.set_state(181);
					recog.base.match_token(CobolPreprocessor_LPARENCHAR,&mut recog.err_handler)?;

					recog.base.set_state(182);
					_la = recog.base.input.la(1);
					if { !(((((_la - 272)) & !0x3f) == 0 && ((1usize << (_la - 272)) & 7) != 0)) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					recog.base.set_state(185);
					recog.err_handler.sync(&mut recog.base)?;
					_la = recog.base.input.la(1);
					if _la==CobolPreprocessor_COMMACHAR {
						{
						recog.base.set_state(183);
						recog.base.match_token(CobolPreprocessor_COMMACHAR,&mut recog.err_handler)?;

						recog.base.set_state(184);
						_la = recog.base.input.la(1);
						if { !(_la==CobolPreprocessor_DD || _la==CobolPreprocessor_NN || _la==CobolPreprocessor_SS || _la==CobolPreprocessor_D_CHAR || _la==CobolPreprocessor_N_CHAR || _la==CobolPreprocessor_S_CHAR) } {
							recog.err_handler.recover_inline(&mut recog.base)?;

						}
						else {
							if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
							recog.err_handler.report_match(&mut recog.base);
							recog.base.consume(&mut recog.err_handler);
						}
						}
					}

					recog.base.set_state(187);
					recog.base.match_token(CobolPreprocessor_RPARENCHAR,&mut recog.err_handler)?;

					}
				}
			,
				34 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 34)?;
					recog.base.enter_outer_alt(None, 34)?;
					{
					recog.base.set_state(188);
					recog.base.match_token(CobolPreprocessor_GDS,&mut recog.err_handler)?;

					}
				}
			,
				35 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 35)?;
					recog.base.enter_outer_alt(None, 35)?;
					{
					recog.base.set_state(189);
					recog.base.match_token(CobolPreprocessor_GRAPHIC,&mut recog.err_handler)?;

					}
				}
			,
				36 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 36)?;
					recog.base.enter_outer_alt(None, 36)?;
					{
					recog.base.set_state(190);
					recog.base.match_token(CobolPreprocessor_INTDATE,&mut recog.err_handler)?;

					recog.base.set_state(191);
					recog.base.match_token(CobolPreprocessor_LPARENCHAR,&mut recog.err_handler)?;

					recog.base.set_state(192);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_ANSI || _la==CobolPreprocessor_LILIAN) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					recog.base.set_state(193);
					recog.base.match_token(CobolPreprocessor_RPARENCHAR,&mut recog.err_handler)?;

					}
				}
			,
				37 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 37)?;
					recog.base.enter_outer_alt(None, 37)?;
					{
					recog.base.set_state(194);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_LANG || _la==CobolPreprocessor_LANGUAGE) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					recog.base.set_state(195);
					recog.base.match_token(CobolPreprocessor_LPARENCHAR,&mut recog.err_handler)?;

					recog.base.set_state(196);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_CS || ((((_la - 50)) & !0x3f) == 0 && ((1usize << (_la - 50)) & 14680067) != 0) || _la==CobolPreprocessor_UE) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					recog.base.set_state(197);
					recog.base.match_token(CobolPreprocessor_RPARENCHAR,&mut recog.err_handler)?;

					}
				}
			,
				38 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 38)?;
					recog.base.enter_outer_alt(None, 38)?;
					{
					recog.base.set_state(198);
					recog.base.match_token(CobolPreprocessor_LEASM,&mut recog.err_handler)?;

					}
				}
			,
				39 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 39)?;
					recog.base.enter_outer_alt(None, 39)?;
					{
					recog.base.set_state(199);
					recog.base.match_token(CobolPreprocessor_LENGTH,&mut recog.err_handler)?;

					}
				}
			,
				40 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 40)?;
					recog.base.enter_outer_alt(None, 40)?;
					{
					recog.base.set_state(200);
					recog.base.match_token(CobolPreprocessor_LIB,&mut recog.err_handler)?;

					}
				}
			,
				41 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 41)?;
					recog.base.enter_outer_alt(None, 41)?;
					{
					recog.base.set_state(201);
					recog.base.match_token(CobolPreprocessor_LIN,&mut recog.err_handler)?;

					}
				}
			,
				42 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 42)?;
					recog.base.enter_outer_alt(None, 42)?;
					{
					recog.base.set_state(202);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_LC || _la==CobolPreprocessor_LINECOUNT) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					recog.base.set_state(203);
					recog.base.match_token(CobolPreprocessor_LPARENCHAR,&mut recog.err_handler)?;

					/*InvokeRule literal*/
					recog.base.set_state(204);
					recog.literal()?;

					recog.base.set_state(205);
					recog.base.match_token(CobolPreprocessor_RPARENCHAR,&mut recog.err_handler)?;

					}
				}
			,
				43 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 43)?;
					recog.base.enter_outer_alt(None, 43)?;
					{
					recog.base.set_state(207);
					recog.base.match_token(CobolPreprocessor_LINKAGE,&mut recog.err_handler)?;

					}
				}
			,
				44 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 44)?;
					recog.base.enter_outer_alt(None, 44)?;
					{
					recog.base.set_state(208);
					recog.base.match_token(CobolPreprocessor_LIST,&mut recog.err_handler)?;

					}
				}
			,
				45 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 45)?;
					recog.base.enter_outer_alt(None, 45)?;
					{
					recog.base.set_state(209);
					recog.base.match_token(CobolPreprocessor_MAP,&mut recog.err_handler)?;

					}
				}
			,
				46 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 46)?;
					recog.base.enter_outer_alt(None, 46)?;
					{
					recog.base.set_state(210);
					recog.base.match_token(CobolPreprocessor_MARGINS,&mut recog.err_handler)?;

					recog.base.set_state(211);
					recog.base.match_token(CobolPreprocessor_LPARENCHAR,&mut recog.err_handler)?;

					/*InvokeRule literal*/
					recog.base.set_state(212);
					recog.literal()?;

					recog.base.set_state(213);
					recog.base.match_token(CobolPreprocessor_COMMACHAR,&mut recog.err_handler)?;

					/*InvokeRule literal*/
					recog.base.set_state(214);
					recog.literal()?;

					recog.base.set_state(217);
					recog.err_handler.sync(&mut recog.base)?;
					_la = recog.base.input.la(1);
					if _la==CobolPreprocessor_COMMACHAR {
						{
						recog.base.set_state(215);
						recog.base.match_token(CobolPreprocessor_COMMACHAR,&mut recog.err_handler)?;

						/*InvokeRule literal*/
						recog.base.set_state(216);
						recog.literal()?;

						}
					}

					recog.base.set_state(219);
					recog.base.match_token(CobolPreprocessor_RPARENCHAR,&mut recog.err_handler)?;

					}
				}
			,
				47 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 47)?;
					recog.base.enter_outer_alt(None, 47)?;
					{
					recog.base.set_state(221);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_MD || _la==CobolPreprocessor_MDECK) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					recog.base.set_state(225);
					recog.err_handler.sync(&mut recog.base)?;
					match  recog.interpreter.adaptive_predict(15,&mut recog.base)? {
						x if x == 1=>{
							{
							recog.base.set_state(222);
							recog.base.match_token(CobolPreprocessor_LPARENCHAR,&mut recog.err_handler)?;

							recog.base.set_state(223);
							_la = recog.base.input.la(1);
							if { !(_la==CobolPreprocessor_COMPILE || _la==CobolPreprocessor_NOC || _la==CobolPreprocessor_NOCOMPILE || _la==CobolPreprocessor_C_CHAR) } {
								recog.err_handler.recover_inline(&mut recog.base)?;

							}
							else {
								if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
								recog.err_handler.report_match(&mut recog.base);
								recog.base.consume(&mut recog.err_handler);
							}
							recog.base.set_state(224);
							recog.base.match_token(CobolPreprocessor_RPARENCHAR,&mut recog.err_handler)?;

							}
						}

						_ => {}
					}
					}
				}
			,
				48 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 48)?;
					recog.base.enter_outer_alt(None, 48)?;
					{
					recog.base.set_state(227);
					recog.base.match_token(CobolPreprocessor_NAME,&mut recog.err_handler)?;

					recog.base.set_state(231);
					recog.err_handler.sync(&mut recog.base)?;
					match  recog.interpreter.adaptive_predict(16,&mut recog.base)? {
						x if x == 1=>{
							{
							recog.base.set_state(228);
							recog.base.match_token(CobolPreprocessor_LPARENCHAR,&mut recog.err_handler)?;

							recog.base.set_state(229);
							_la = recog.base.input.la(1);
							if { !(_la==CobolPreprocessor_ALIAS || _la==CobolPreprocessor_NOALIAS) } {
								recog.err_handler.recover_inline(&mut recog.base)?;

							}
							else {
								if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
								recog.err_handler.report_match(&mut recog.base);
								recog.base.consume(&mut recog.err_handler);
							}
							recog.base.set_state(230);
							recog.base.match_token(CobolPreprocessor_RPARENCHAR,&mut recog.err_handler)?;

							}
						}

						_ => {}
					}
					}
				}
			,
				49 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 49)?;
					recog.base.enter_outer_alt(None, 49)?;
					{
					recog.base.set_state(233);
					recog.base.match_token(CobolPreprocessor_NATLANG,&mut recog.err_handler)?;

					recog.base.set_state(234);
					recog.base.match_token(CobolPreprocessor_LPARENCHAR,&mut recog.err_handler)?;

					recog.base.set_state(235);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_CS || _la==CobolPreprocessor_EN || _la==CobolPreprocessor_KA) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					recog.base.set_state(236);
					recog.base.match_token(CobolPreprocessor_RPARENCHAR,&mut recog.err_handler)?;

					}
				}
			,
				50 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 50)?;
					recog.base.enter_outer_alt(None, 50)?;
					{
					recog.base.set_state(237);
					recog.base.match_token(CobolPreprocessor_NOADATA,&mut recog.err_handler)?;

					}
				}
			,
				51 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 51)?;
					recog.base.enter_outer_alt(None, 51)?;
					{
					recog.base.set_state(238);
					recog.base.match_token(CobolPreprocessor_NOADV,&mut recog.err_handler)?;

					}
				}
			,
				52 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 52)?;
					recog.base.enter_outer_alt(None, 52)?;
					{
					recog.base.set_state(239);
					recog.base.match_token(CobolPreprocessor_NOAWO,&mut recog.err_handler)?;

					}
				}
			,
				53 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 53)?;
					recog.base.enter_outer_alt(None, 53)?;
					{
					recog.base.set_state(240);
					recog.base.match_token(CobolPreprocessor_NOBLOCK0,&mut recog.err_handler)?;

					}
				}
			,
				54 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 54)?;
					recog.base.enter_outer_alt(None, 54)?;
					{
					recog.base.set_state(241);
					recog.base.match_token(CobolPreprocessor_NOCBLCARD,&mut recog.err_handler)?;

					}
				}
			,
				55 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 55)?;
					recog.base.enter_outer_alt(None, 55)?;
					{
					recog.base.set_state(242);
					recog.base.match_token(CobolPreprocessor_NOCICS,&mut recog.err_handler)?;

					}
				}
			,
				56 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 56)?;
					recog.base.enter_outer_alt(None, 56)?;
					{
					recog.base.set_state(243);
					recog.base.match_token(CobolPreprocessor_NOCMPR2,&mut recog.err_handler)?;

					}
				}
			,
				57 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 57)?;
					recog.base.enter_outer_alt(None, 57)?;
					{
					recog.base.set_state(244);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_NOC || _la==CobolPreprocessor_NOCOMPILE) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					recog.base.set_state(248);
					recog.err_handler.sync(&mut recog.base)?;
					match  recog.interpreter.adaptive_predict(17,&mut recog.base)? {
						x if x == 1=>{
							{
							recog.base.set_state(245);
							recog.base.match_token(CobolPreprocessor_LPARENCHAR,&mut recog.err_handler)?;

							recog.base.set_state(246);
							_la = recog.base.input.la(1);
							if { !(((((_la - 270)) & !0x3f) == 0 && ((1usize << (_la - 270)) & 641) != 0)) } {
								recog.err_handler.recover_inline(&mut recog.base)?;

							}
							else {
								if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
								recog.err_handler.report_match(&mut recog.base);
								recog.base.consume(&mut recog.err_handler);
							}
							recog.base.set_state(247);
							recog.base.match_token(CobolPreprocessor_RPARENCHAR,&mut recog.err_handler)?;

							}
						}

						_ => {}
					}
					}
				}
			,
				58 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 58)?;
					recog.base.enter_outer_alt(None, 58)?;
					{
					recog.base.set_state(250);
					recog.base.match_token(CobolPreprocessor_NOCPSM,&mut recog.err_handler)?;

					}
				}
			,
				59 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 59)?;
					recog.base.enter_outer_alt(None, 59)?;
					{
					recog.base.set_state(251);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_NOCURR || _la==CobolPreprocessor_NOCURRENCY) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					}
				}
			,
				60 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 60)?;
					recog.base.enter_outer_alt(None, 60)?;
					{
					recog.base.set_state(252);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_NODATEPROC || _la==CobolPreprocessor_NODP) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					}
				}
			,
				61 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 61)?;
					recog.base.enter_outer_alt(None, 61)?;
					{
					recog.base.set_state(253);
					recog.base.match_token(CobolPreprocessor_NODBCS,&mut recog.err_handler)?;

					}
				}
			,
				62 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 62)?;
					recog.base.enter_outer_alt(None, 62)?;
					{
					recog.base.set_state(254);
					recog.base.match_token(CobolPreprocessor_NODEBUG,&mut recog.err_handler)?;

					}
				}
			,
				63 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 63)?;
					recog.base.enter_outer_alt(None, 63)?;
					{
					recog.base.set_state(255);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_NOD || _la==CobolPreprocessor_NODECK) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					}
				}
			,
				64 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 64)?;
					recog.base.enter_outer_alt(None, 64)?;
					{
					recog.base.set_state(256);
					recog.base.match_token(CobolPreprocessor_NODLL,&mut recog.err_handler)?;

					}
				}
			,
				65 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 65)?;
					recog.base.enter_outer_alt(None, 65)?;
					{
					recog.base.set_state(257);
					recog.base.match_token(CobolPreprocessor_NODE,&mut recog.err_handler)?;

					}
				}
			,
				66 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 66)?;
					recog.base.enter_outer_alt(None, 66)?;
					{
					recog.base.set_state(258);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_NODU || _la==CobolPreprocessor_NODUMP) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					}
				}
			,
				67 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 67)?;
					recog.base.enter_outer_alt(None, 67)?;
					{
					recog.base.set_state(259);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_NODIAGTRUNC || _la==CobolPreprocessor_NODTR) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					}
				}
			,
				68 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 68)?;
					recog.base.enter_outer_alt(None, 68)?;
					{
					recog.base.set_state(260);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_NODYN || _la==CobolPreprocessor_NODYNAM) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					}
				}
			,
				69 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 69)?;
					recog.base.enter_outer_alt(None, 69)?;
					{
					recog.base.set_state(261);
					recog.base.match_token(CobolPreprocessor_NOEDF,&mut recog.err_handler)?;

					}
				}
			,
				70 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 70)?;
					recog.base.enter_outer_alt(None, 70)?;
					{
					recog.base.set_state(262);
					recog.base.match_token(CobolPreprocessor_NOEPILOG,&mut recog.err_handler)?;

					}
				}
			,
				71 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 71)?;
					recog.base.enter_outer_alt(None, 71)?;
					{
					recog.base.set_state(263);
					recog.base.match_token(CobolPreprocessor_NOEXIT,&mut recog.err_handler)?;

					}
				}
			,
				72 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 72)?;
					recog.base.enter_outer_alt(None, 72)?;
					{
					recog.base.set_state(264);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_NOEXP || _la==CobolPreprocessor_NOEXPORTALL) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					}
				}
			,
				73 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 73)?;
					recog.base.enter_outer_alt(None, 73)?;
					{
					recog.base.set_state(265);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_NOFASTSRT || _la==CobolPreprocessor_NOFSRT) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					}
				}
			,
				74 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 74)?;
					recog.base.enter_outer_alt(None, 74)?;
					{
					recog.base.set_state(266);
					recog.base.match_token(CobolPreprocessor_NOFEPI,&mut recog.err_handler)?;

					}
				}
			,
				75 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 75)?;
					recog.base.enter_outer_alt(None, 75)?;
					{
					recog.base.set_state(267);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_NOF || _la==CobolPreprocessor_NOFLAG) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					}
				}
			,
				76 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 76)?;
					recog.base.enter_outer_alt(None, 76)?;
					{
					recog.base.set_state(268);
					recog.base.match_token(CobolPreprocessor_NOFLAGMIG,&mut recog.err_handler)?;

					}
				}
			,
				77 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 77)?;
					recog.base.enter_outer_alt(None, 77)?;
					{
					recog.base.set_state(269);
					recog.base.match_token(CobolPreprocessor_NOFLAGSTD,&mut recog.err_handler)?;

					}
				}
			,
				78 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 78)?;
					recog.base.enter_outer_alt(None, 78)?;
					{
					recog.base.set_state(270);
					recog.base.match_token(CobolPreprocessor_NOGRAPHIC,&mut recog.err_handler)?;

					}
				}
			,
				79 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 79)?;
					recog.base.enter_outer_alt(None, 79)?;
					{
					recog.base.set_state(271);
					recog.base.match_token(CobolPreprocessor_NOLENGTH,&mut recog.err_handler)?;

					}
				}
			,
				80 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 80)?;
					recog.base.enter_outer_alt(None, 80)?;
					{
					recog.base.set_state(272);
					recog.base.match_token(CobolPreprocessor_NOLIB,&mut recog.err_handler)?;

					}
				}
			,
				81 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 81)?;
					recog.base.enter_outer_alt(None, 81)?;
					{
					recog.base.set_state(273);
					recog.base.match_token(CobolPreprocessor_NOLINKAGE,&mut recog.err_handler)?;

					}
				}
			,
				82 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 82)?;
					recog.base.enter_outer_alt(None, 82)?;
					{
					recog.base.set_state(274);
					recog.base.match_token(CobolPreprocessor_NOLIST,&mut recog.err_handler)?;

					}
				}
			,
				83 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 83)?;
					recog.base.enter_outer_alt(None, 83)?;
					{
					recog.base.set_state(275);
					recog.base.match_token(CobolPreprocessor_NOMAP,&mut recog.err_handler)?;

					}
				}
			,
				84 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 84)?;
					recog.base.enter_outer_alt(None, 84)?;
					{
					recog.base.set_state(276);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_NOMD || _la==CobolPreprocessor_NOMDECK) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					}
				}
			,
				85 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 85)?;
					recog.base.enter_outer_alt(None, 85)?;
					{
					recog.base.set_state(277);
					recog.base.match_token(CobolPreprocessor_NONAME,&mut recog.err_handler)?;

					}
				}
			,
				86 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 86)?;
					recog.base.enter_outer_alt(None, 86)?;
					{
					recog.base.set_state(278);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_NONUM || _la==CobolPreprocessor_NONUMBER) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					}
				}
			,
				87 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 87)?;
					recog.base.enter_outer_alt(None, 87)?;
					{
					recog.base.set_state(279);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_NOOBJ || _la==CobolPreprocessor_NOOBJECT) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					}
				}
			,
				88 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 88)?;
					recog.base.enter_outer_alt(None, 88)?;
					{
					recog.base.set_state(280);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_NOOFF || _la==CobolPreprocessor_NOOFFSET) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					}
				}
			,
				89 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 89)?;
					recog.base.enter_outer_alt(None, 89)?;
					{
					recog.base.set_state(281);
					recog.base.match_token(CobolPreprocessor_NOOPSEQUENCE,&mut recog.err_handler)?;

					}
				}
			,
				90 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 90)?;
					recog.base.enter_outer_alt(None, 90)?;
					{
					recog.base.set_state(282);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_NOOPT || _la==CobolPreprocessor_NOOPTIMIZE) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					}
				}
			,
				91 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 91)?;
					recog.base.enter_outer_alt(None, 91)?;
					{
					recog.base.set_state(283);
					recog.base.match_token(CobolPreprocessor_NOOPTIONS,&mut recog.err_handler)?;

					}
				}
			,
				92 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 92)?;
					recog.base.enter_outer_alt(None, 92)?;
					{
					recog.base.set_state(284);
					recog.base.match_token(CobolPreprocessor_NOP,&mut recog.err_handler)?;

					}
				}
			,
				93 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 93)?;
					recog.base.enter_outer_alt(None, 93)?;
					{
					recog.base.set_state(285);
					recog.base.match_token(CobolPreprocessor_NOPROLOG,&mut recog.err_handler)?;

					}
				}
			,
				94 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 94)?;
					recog.base.enter_outer_alt(None, 94)?;
					{
					recog.base.set_state(286);
					recog.base.match_token(CobolPreprocessor_NORENT,&mut recog.err_handler)?;

					}
				}
			,
				95 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 95)?;
					recog.base.enter_outer_alt(None, 95)?;
					{
					recog.base.set_state(287);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_NOSEQ || _la==CobolPreprocessor_NOSEQUENCE) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					}
				}
			,
				96 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 96)?;
					recog.base.enter_outer_alt(None, 96)?;
					{
					recog.base.set_state(288);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_NOS || _la==CobolPreprocessor_NOSOURCE) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					}
				}
			,
				97 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 97)?;
					recog.base.enter_outer_alt(None, 97)?;
					{
					recog.base.set_state(289);
					recog.base.match_token(CobolPreprocessor_NOSPIE,&mut recog.err_handler)?;

					}
				}
			,
				98 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 98)?;
					recog.base.enter_outer_alt(None, 98)?;
					{
					recog.base.set_state(290);
					recog.base.match_token(CobolPreprocessor_NOSQL,&mut recog.err_handler)?;

					}
				}
			,
				99 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 99)?;
					recog.base.enter_outer_alt(None, 99)?;
					{
					recog.base.set_state(291);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_NOSQLC || _la==CobolPreprocessor_NOSQLCCSID) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					}
				}
			,
				100 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 100)?;
					recog.base.enter_outer_alt(None, 100)?;
					{
					recog.base.set_state(292);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_NOSSR || _la==CobolPreprocessor_NOSSRANGE) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					}
				}
			,
				101 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 101)?;
					recog.base.enter_outer_alt(None, 101)?;
					{
					recog.base.set_state(293);
					recog.base.match_token(CobolPreprocessor_NOSTDTRUNC,&mut recog.err_handler)?;

					}
				}
			,
				102 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 102)?;
					recog.base.enter_outer_alt(None, 102)?;
					{
					recog.base.set_state(294);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_NOTERM || _la==CobolPreprocessor_NOTERMINAL) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					}
				}
			,
				103 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 103)?;
					recog.base.enter_outer_alt(None, 103)?;
					{
					recog.base.set_state(295);
					recog.base.match_token(CobolPreprocessor_NOTEST,&mut recog.err_handler)?;

					}
				}
			,
				104 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 104)?;
					recog.base.enter_outer_alt(None, 104)?;
					{
					recog.base.set_state(296);
					recog.base.match_token(CobolPreprocessor_NOTHREAD,&mut recog.err_handler)?;

					}
				}
			,
				105 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 105)?;
					recog.base.enter_outer_alt(None, 105)?;
					{
					recog.base.set_state(297);
					recog.base.match_token(CobolPreprocessor_NOVBREF,&mut recog.err_handler)?;

					}
				}
			,
				106 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 106)?;
					recog.base.enter_outer_alt(None, 106)?;
					{
					recog.base.set_state(298);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_NOWD || _la==CobolPreprocessor_NOWORD) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					}
				}
			,
				107 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 107)?;
					recog.base.enter_outer_alt(None, 107)?;
					{
					recog.base.set_state(299);
					recog.base.match_token(CobolPreprocessor_NSEQ,&mut recog.err_handler)?;

					}
				}
			,
				108 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 108)?;
					recog.base.enter_outer_alt(None, 108)?;
					{
					recog.base.set_state(300);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_NS || _la==CobolPreprocessor_NSYMBOL) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					recog.base.set_state(301);
					recog.base.match_token(CobolPreprocessor_LPARENCHAR,&mut recog.err_handler)?;

					recog.base.set_state(302);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_DBCS || _la==CobolPreprocessor_NAT || _la==CobolPreprocessor_NATIONAL) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					recog.base.set_state(303);
					recog.base.match_token(CobolPreprocessor_RPARENCHAR,&mut recog.err_handler)?;

					}
				}
			,
				109 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 109)?;
					recog.base.enter_outer_alt(None, 109)?;
					{
					recog.base.set_state(304);
					recog.base.match_token(CobolPreprocessor_NOVBREF,&mut recog.err_handler)?;

					}
				}
			,
				110 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 110)?;
					recog.base.enter_outer_alt(None, 110)?;
					{
					recog.base.set_state(305);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_NOX || _la==CobolPreprocessor_NOXREF) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					}
				}
			,
				111 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 111)?;
					recog.base.enter_outer_alt(None, 111)?;
					{
					recog.base.set_state(306);
					recog.base.match_token(CobolPreprocessor_NOZWB,&mut recog.err_handler)?;

					}
				}
			,
				112 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 112)?;
					recog.base.enter_outer_alt(None, 112)?;
					{
					recog.base.set_state(307);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_NUM || _la==CobolPreprocessor_NUMBER) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					}
				}
			,
				113 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 113)?;
					recog.base.enter_outer_alt(None, 113)?;
					{
					recog.base.set_state(308);
					recog.base.match_token(CobolPreprocessor_NUMPROC,&mut recog.err_handler)?;

					recog.base.set_state(309);
					recog.base.match_token(CobolPreprocessor_LPARENCHAR,&mut recog.err_handler)?;

					recog.base.set_state(310);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_MIG || _la==CobolPreprocessor_NOPFD || _la==CobolPreprocessor_PFD) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					recog.base.set_state(311);
					recog.base.match_token(CobolPreprocessor_RPARENCHAR,&mut recog.err_handler)?;

					}
				}
			,
				114 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 114)?;
					recog.base.enter_outer_alt(None, 114)?;
					{
					recog.base.set_state(312);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_OBJ || _la==CobolPreprocessor_OBJECT) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					}
				}
			,
				115 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 115)?;
					recog.base.enter_outer_alt(None, 115)?;
					{
					recog.base.set_state(313);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_OFF || _la==CobolPreprocessor_OFFSET) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					}
				}
			,
				116 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 116)?;
					recog.base.enter_outer_alt(None, 116)?;
					{
					recog.base.set_state(314);
					recog.base.match_token(CobolPreprocessor_OPMARGINS,&mut recog.err_handler)?;

					recog.base.set_state(315);
					recog.base.match_token(CobolPreprocessor_LPARENCHAR,&mut recog.err_handler)?;

					/*InvokeRule literal*/
					recog.base.set_state(316);
					recog.literal()?;

					recog.base.set_state(317);
					recog.base.match_token(CobolPreprocessor_COMMACHAR,&mut recog.err_handler)?;

					/*InvokeRule literal*/
					recog.base.set_state(318);
					recog.literal()?;

					recog.base.set_state(321);
					recog.err_handler.sync(&mut recog.base)?;
					_la = recog.base.input.la(1);
					if _la==CobolPreprocessor_COMMACHAR {
						{
						recog.base.set_state(319);
						recog.base.match_token(CobolPreprocessor_COMMACHAR,&mut recog.err_handler)?;

						/*InvokeRule literal*/
						recog.base.set_state(320);
						recog.literal()?;

						}
					}

					recog.base.set_state(323);
					recog.base.match_token(CobolPreprocessor_RPARENCHAR,&mut recog.err_handler)?;

					}
				}
			,
				117 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 117)?;
					recog.base.enter_outer_alt(None, 117)?;
					{
					recog.base.set_state(325);
					recog.base.match_token(CobolPreprocessor_OPSEQUENCE,&mut recog.err_handler)?;

					recog.base.set_state(326);
					recog.base.match_token(CobolPreprocessor_LPARENCHAR,&mut recog.err_handler)?;

					/*InvokeRule literal*/
					recog.base.set_state(327);
					recog.literal()?;

					recog.base.set_state(328);
					recog.base.match_token(CobolPreprocessor_COMMACHAR,&mut recog.err_handler)?;

					/*InvokeRule literal*/
					recog.base.set_state(329);
					recog.literal()?;

					recog.base.set_state(330);
					recog.base.match_token(CobolPreprocessor_RPARENCHAR,&mut recog.err_handler)?;

					}
				}
			,
				118 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 118)?;
					recog.base.enter_outer_alt(None, 118)?;
					{
					recog.base.set_state(332);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_OPT || _la==CobolPreprocessor_OPTIMIZE) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					recog.base.set_state(336);
					recog.err_handler.sync(&mut recog.base)?;
					match  recog.interpreter.adaptive_predict(19,&mut recog.base)? {
						x if x == 1=>{
							{
							recog.base.set_state(333);
							recog.base.match_token(CobolPreprocessor_LPARENCHAR,&mut recog.err_handler)?;

							recog.base.set_state(334);
							_la = recog.base.input.la(1);
							if { !(_la==CobolPreprocessor_FULL || _la==CobolPreprocessor_STD) } {
								recog.err_handler.recover_inline(&mut recog.base)?;

							}
							else {
								if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
								recog.err_handler.report_match(&mut recog.base);
								recog.base.consume(&mut recog.err_handler);
							}
							recog.base.set_state(335);
							recog.base.match_token(CobolPreprocessor_RPARENCHAR,&mut recog.err_handler)?;

							}
						}

						_ => {}
					}
					}
				}
			,
				119 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 119)?;
					recog.base.enter_outer_alt(None, 119)?;
					{
					recog.base.set_state(338);
					recog.base.match_token(CobolPreprocessor_OPTFILE,&mut recog.err_handler)?;

					}
				}
			,
				120 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 120)?;
					recog.base.enter_outer_alt(None, 120)?;
					{
					recog.base.set_state(339);
					recog.base.match_token(CobolPreprocessor_OPTIONS,&mut recog.err_handler)?;

					}
				}
			,
				121 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 121)?;
					recog.base.enter_outer_alt(None, 121)?;
					{
					recog.base.set_state(340);
					recog.base.match_token(CobolPreprocessor_OP,&mut recog.err_handler)?;

					}
				}
			,
				122 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 122)?;
					recog.base.enter_outer_alt(None, 122)?;
					{
					recog.base.set_state(341);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_OUT || _la==CobolPreprocessor_OUTDD) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					recog.base.set_state(342);
					recog.base.match_token(CobolPreprocessor_LPARENCHAR,&mut recog.err_handler)?;

					/*InvokeRule cobolWord*/
					recog.base.set_state(343);
					recog.cobolWord()?;

					recog.base.set_state(344);
					recog.base.match_token(CobolPreprocessor_RPARENCHAR,&mut recog.err_handler)?;

					}
				}
			,
				123 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 123)?;
					recog.base.enter_outer_alt(None, 123)?;
					{
					recog.base.set_state(346);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_PGMN || _la==CobolPreprocessor_PGMNAME) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					recog.base.set_state(347);
					recog.base.match_token(CobolPreprocessor_LPARENCHAR,&mut recog.err_handler)?;

					recog.base.set_state(348);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_CO || _la==CobolPreprocessor_COMPAT || ((((_la - 85)) & !0x3f) == 0 && ((1usize << (_la - 85)) & 2071) != 0) || ((((_la - 256)) & !0x3f) == 0 && ((1usize << (_la - 256)) & 4456449) != 0)) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					recog.base.set_state(349);
					recog.base.match_token(CobolPreprocessor_RPARENCHAR,&mut recog.err_handler)?;

					}
				}
			,
				124 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 124)?;
					recog.base.enter_outer_alt(None, 124)?;
					{
					recog.base.set_state(350);
					recog.base.match_token(CobolPreprocessor_PROLOG,&mut recog.err_handler)?;

					}
				}
			,
				125 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 125)?;
					recog.base.enter_outer_alt(None, 125)?;
					{
					recog.base.set_state(351);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_QUOTE || _la==CobolPreprocessor_Q_CHAR) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					}
				}
			,
				126 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 126)?;
					recog.base.enter_outer_alt(None, 126)?;
					{
					recog.base.set_state(352);
					recog.base.match_token(CobolPreprocessor_RENT,&mut recog.err_handler)?;

					}
				}
			,
				127 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 127)?;
					recog.base.enter_outer_alt(None, 127)?;
					{
					recog.base.set_state(353);
					recog.base.match_token(CobolPreprocessor_RMODE,&mut recog.err_handler)?;

					recog.base.set_state(354);
					recog.base.match_token(CobolPreprocessor_LPARENCHAR,&mut recog.err_handler)?;

					recog.base.set_state(358);
					recog.err_handler.sync(&mut recog.base)?;
					match recog.base.input.la(1) {
					CobolPreprocessor_ANY 
						=> {
							{
							recog.base.set_state(355);
							recog.base.match_token(CobolPreprocessor_ANY,&mut recog.err_handler)?;

							}
						}

					CobolPreprocessor_AUTO 
						=> {
							{
							recog.base.set_state(356);
							recog.base.match_token(CobolPreprocessor_AUTO,&mut recog.err_handler)?;

							}
						}

					CobolPreprocessor_NONNUMERICLITERAL |CobolPreprocessor_NUMERICLITERAL 
						=> {
							{
							/*InvokeRule literal*/
							recog.base.set_state(357);
							recog.literal()?;

							}
						}

						_ => Err(ANTLRError::NoAltError(NoViableAltError::new(&mut recog.base)))?
					}
					recog.base.set_state(360);
					recog.base.match_token(CobolPreprocessor_RPARENCHAR,&mut recog.err_handler)?;

					}
				}
			,
				128 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 128)?;
					recog.base.enter_outer_alt(None, 128)?;
					{
					recog.base.set_state(361);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_SEQ || _la==CobolPreprocessor_SEQUENCE) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					recog.base.set_state(368);
					recog.err_handler.sync(&mut recog.base)?;
					match  recog.interpreter.adaptive_predict(21,&mut recog.base)? {
						x if x == 1=>{
							{
							recog.base.set_state(362);
							recog.base.match_token(CobolPreprocessor_LPARENCHAR,&mut recog.err_handler)?;

							/*InvokeRule literal*/
							recog.base.set_state(363);
							recog.literal()?;

							recog.base.set_state(364);
							recog.base.match_token(CobolPreprocessor_COMMACHAR,&mut recog.err_handler)?;

							/*InvokeRule literal*/
							recog.base.set_state(365);
							recog.literal()?;

							recog.base.set_state(366);
							recog.base.match_token(CobolPreprocessor_RPARENCHAR,&mut recog.err_handler)?;

							}
						}

						_ => {}
					}
					}
				}
			,
				129 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 129)?;
					recog.base.enter_outer_alt(None, 129)?;
					{
					recog.base.set_state(370);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_SIZE || _la==CobolPreprocessor_SZ) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					recog.base.set_state(371);
					recog.base.match_token(CobolPreprocessor_LPARENCHAR,&mut recog.err_handler)?;

					recog.base.set_state(374);
					recog.err_handler.sync(&mut recog.base)?;
					match recog.base.input.la(1) {
					CobolPreprocessor_MAX 
						=> {
							{
							recog.base.set_state(372);
							recog.base.match_token(CobolPreprocessor_MAX,&mut recog.err_handler)?;

							}
						}

					CobolPreprocessor_NONNUMERICLITERAL |CobolPreprocessor_NUMERICLITERAL 
						=> {
							{
							/*InvokeRule literal*/
							recog.base.set_state(373);
							recog.literal()?;

							}
						}

						_ => Err(ANTLRError::NoAltError(NoViableAltError::new(&mut recog.base)))?
					}
					recog.base.set_state(376);
					recog.base.match_token(CobolPreprocessor_RPARENCHAR,&mut recog.err_handler)?;

					}
				}
			,
				130 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 130)?;
					recog.base.enter_outer_alt(None, 130)?;
					{
					recog.base.set_state(377);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_SOURCE || _la==CobolPreprocessor_S_CHAR) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					}
				}
			,
				131 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 131)?;
					recog.base.enter_outer_alt(None, 131)?;
					{
					recog.base.set_state(378);
					recog.base.match_token(CobolPreprocessor_SP,&mut recog.err_handler)?;

					}
				}
			,
				132 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 132)?;
					recog.base.enter_outer_alt(None, 132)?;
					{
					recog.base.set_state(379);
					recog.base.match_token(CobolPreprocessor_SPACE,&mut recog.err_handler)?;

					recog.base.set_state(380);
					recog.base.match_token(CobolPreprocessor_LPARENCHAR,&mut recog.err_handler)?;

					/*InvokeRule literal*/
					recog.base.set_state(381);
					recog.literal()?;

					recog.base.set_state(382);
					recog.base.match_token(CobolPreprocessor_RPARENCHAR,&mut recog.err_handler)?;

					}
				}
			,
				133 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 133)?;
					recog.base.enter_outer_alt(None, 133)?;
					{
					recog.base.set_state(384);
					recog.base.match_token(CobolPreprocessor_SPIE,&mut recog.err_handler)?;

					}
				}
			,
				134 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 134)?;
					recog.base.enter_outer_alt(None, 134)?;
					{
					recog.base.set_state(385);
					recog.base.match_token(CobolPreprocessor_SQL,&mut recog.err_handler)?;

					recog.base.set_state(390);
					recog.err_handler.sync(&mut recog.base)?;
					match  recog.interpreter.adaptive_predict(23,&mut recog.base)? {
						x if x == 1=>{
							{
							recog.base.set_state(386);
							recog.base.match_token(CobolPreprocessor_LPARENCHAR,&mut recog.err_handler)?;

							/*InvokeRule literal*/
							recog.base.set_state(387);
							recog.literal()?;

							recog.base.set_state(388);
							recog.base.match_token(CobolPreprocessor_RPARENCHAR,&mut recog.err_handler)?;

							}
						}

						_ => {}
					}
					}
				}
			,
				135 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 135)?;
					recog.base.enter_outer_alt(None, 135)?;
					{
					recog.base.set_state(392);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_SQLC || _la==CobolPreprocessor_SQLCCSID) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					}
				}
			,
				136 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 136)?;
					recog.base.enter_outer_alt(None, 136)?;
					{
					recog.base.set_state(393);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_SSR || _la==CobolPreprocessor_SSRANGE) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					}
				}
			,
				137 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 137)?;
					recog.base.enter_outer_alt(None, 137)?;
					{
					recog.base.set_state(394);
					recog.base.match_token(CobolPreprocessor_SYSEIB,&mut recog.err_handler)?;

					}
				}
			,
				138 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 138)?;
					recog.base.enter_outer_alt(None, 138)?;
					{
					recog.base.set_state(395);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_TERM || _la==CobolPreprocessor_TERMINAL) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					}
				}
			,
				139 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 139)?;
					recog.base.enter_outer_alt(None, 139)?;
					{
					recog.base.set_state(396);
					recog.base.match_token(CobolPreprocessor_TEST,&mut recog.err_handler)?;

					recog.base.set_state(414);
					recog.err_handler.sync(&mut recog.base)?;
					match  recog.interpreter.adaptive_predict(29,&mut recog.base)? {
						x if x == 1=>{
							{
							recog.base.set_state(397);
							recog.base.match_token(CobolPreprocessor_LPARENCHAR,&mut recog.err_handler)?;

							recog.base.set_state(399);
							recog.err_handler.sync(&mut recog.base)?;
							_la = recog.base.input.la(1);
							if _la==CobolPreprocessor_HOOK || _la==CobolPreprocessor_NOHOOK {
								{
								recog.base.set_state(398);
								_la = recog.base.input.la(1);
								if { !(_la==CobolPreprocessor_HOOK || _la==CobolPreprocessor_NOHOOK) } {
									recog.err_handler.recover_inline(&mut recog.base)?;

								}
								else {
									if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
									recog.err_handler.report_match(&mut recog.base);
									recog.base.consume(&mut recog.err_handler);
								}
								}
							}

							recog.base.set_state(402);
							recog.err_handler.sync(&mut recog.base)?;
							match  recog.interpreter.adaptive_predict(25,&mut recog.base)? {
								x if x == 1=>{
									{
									recog.base.set_state(401);
									recog.base.match_token(CobolPreprocessor_COMMACHAR,&mut recog.err_handler)?;

									}
								}

								_ => {}
							}
							recog.base.set_state(405);
							recog.err_handler.sync(&mut recog.base)?;
							_la = recog.base.input.la(1);
							if _la==CobolPreprocessor_NOSEP || _la==CobolPreprocessor_NOSEPARATE || _la==CobolPreprocessor_SEP || _la==CobolPreprocessor_SEPARATE {
								{
								recog.base.set_state(404);
								_la = recog.base.input.la(1);
								if { !(_la==CobolPreprocessor_NOSEP || _la==CobolPreprocessor_NOSEPARATE || _la==CobolPreprocessor_SEP || _la==CobolPreprocessor_SEPARATE) } {
									recog.err_handler.recover_inline(&mut recog.base)?;

								}
								else {
									if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
									recog.err_handler.report_match(&mut recog.base);
									recog.base.consume(&mut recog.err_handler);
								}
								}
							}

							recog.base.set_state(408);
							recog.err_handler.sync(&mut recog.base)?;
							_la = recog.base.input.la(1);
							if _la==CobolPreprocessor_COMMACHAR {
								{
								recog.base.set_state(407);
								recog.base.match_token(CobolPreprocessor_COMMACHAR,&mut recog.err_handler)?;

								}
							}

							recog.base.set_state(411);
							recog.err_handler.sync(&mut recog.base)?;
							_la = recog.base.input.la(1);
							if _la==CobolPreprocessor_EJPD || _la==CobolPreprocessor_NOEJPD {
								{
								recog.base.set_state(410);
								_la = recog.base.input.la(1);
								if { !(_la==CobolPreprocessor_EJPD || _la==CobolPreprocessor_NOEJPD) } {
									recog.err_handler.recover_inline(&mut recog.base)?;

								}
								else {
									if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
									recog.err_handler.report_match(&mut recog.base);
									recog.base.consume(&mut recog.err_handler);
								}
								}
							}

							recog.base.set_state(413);
							recog.base.match_token(CobolPreprocessor_RPARENCHAR,&mut recog.err_handler)?;

							}
						}

						_ => {}
					}
					}
				}
			,
				140 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 140)?;
					recog.base.enter_outer_alt(None, 140)?;
					{
					recog.base.set_state(416);
					recog.base.match_token(CobolPreprocessor_THREAD,&mut recog.err_handler)?;

					}
				}
			,
				141 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 141)?;
					recog.base.enter_outer_alt(None, 141)?;
					{
					recog.base.set_state(417);
					recog.base.match_token(CobolPreprocessor_TRUNC,&mut recog.err_handler)?;

					recog.base.set_state(418);
					recog.base.match_token(CobolPreprocessor_LPARENCHAR,&mut recog.err_handler)?;

					recog.base.set_state(419);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_BIN || _la==CobolPreprocessor_OPT || _la==CobolPreprocessor_STD) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					recog.base.set_state(420);
					recog.base.match_token(CobolPreprocessor_RPARENCHAR,&mut recog.err_handler)?;

					}
				}
			,
				142 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 142)?;
					recog.base.enter_outer_alt(None, 142)?;
					{
					recog.base.set_state(421);
					recog.base.match_token(CobolPreprocessor_VBREF,&mut recog.err_handler)?;

					}
				}
			,
				143 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 143)?;
					recog.base.enter_outer_alt(None, 143)?;
					{
					recog.base.set_state(422);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_WD || _la==CobolPreprocessor_WORD) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					recog.base.set_state(423);
					recog.base.match_token(CobolPreprocessor_LPARENCHAR,&mut recog.err_handler)?;

					/*InvokeRule cobolWord*/
					recog.base.set_state(424);
					recog.cobolWord()?;

					recog.base.set_state(425);
					recog.base.match_token(CobolPreprocessor_RPARENCHAR,&mut recog.err_handler)?;

					}
				}
			,
				144 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 144)?;
					recog.base.enter_outer_alt(None, 144)?;
					{
					recog.base.set_state(427);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_XMLPARSE || _la==CobolPreprocessor_XP) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					recog.base.set_state(428);
					recog.base.match_token(CobolPreprocessor_LPARENCHAR,&mut recog.err_handler)?;

					recog.base.set_state(429);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_COMPAT || ((((_la - 261)) & !0x3f) == 0 && ((1usize << (_la - 261)) & 524417) != 0)) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					recog.base.set_state(430);
					recog.base.match_token(CobolPreprocessor_RPARENCHAR,&mut recog.err_handler)?;

					}
				}
			,
				145 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 145)?;
					recog.base.enter_outer_alt(None, 145)?;
					{
					recog.base.set_state(431);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_XREF || _la==CobolPreprocessor_X_CHAR) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					recog.base.set_state(437);
					recog.err_handler.sync(&mut recog.base)?;
					match  recog.interpreter.adaptive_predict(31,&mut recog.base)? {
						x if x == 1=>{
							{
							recog.base.set_state(432);
							recog.base.match_token(CobolPreprocessor_LPARENCHAR,&mut recog.err_handler)?;

							recog.base.set_state(434);
							recog.err_handler.sync(&mut recog.base)?;
							_la = recog.base.input.la(1);
							if _la==CobolPreprocessor_FULL || _la==CobolPreprocessor_SHORT {
								{
								recog.base.set_state(433);
								_la = recog.base.input.la(1);
								if { !(_la==CobolPreprocessor_FULL || _la==CobolPreprocessor_SHORT) } {
									recog.err_handler.recover_inline(&mut recog.base)?;

								}
								else {
									if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
									recog.err_handler.report_match(&mut recog.base);
									recog.base.consume(&mut recog.err_handler);
								}
								}
							}

							recog.base.set_state(436);
							recog.base.match_token(CobolPreprocessor_RPARENCHAR,&mut recog.err_handler)?;

							}
						}

						_ => {}
					}
					}
				}
			,
				146 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 146)?;
					recog.base.enter_outer_alt(None, 146)?;
					{
					recog.base.set_state(439);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_YEARWINDOW || _la==CobolPreprocessor_YW) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					recog.base.set_state(440);
					recog.base.match_token(CobolPreprocessor_LPARENCHAR,&mut recog.err_handler)?;

					/*InvokeRule literal*/
					recog.base.set_state(441);
					recog.literal()?;

					recog.base.set_state(442);
					recog.base.match_token(CobolPreprocessor_RPARENCHAR,&mut recog.err_handler)?;

					}
				}
			,
				147 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 147)?;
					recog.base.enter_outer_alt(None, 147)?;
					{
					recog.base.set_state(444);
					recog.base.match_token(CobolPreprocessor_ZWB,&mut recog.err_handler)?;

					}
				}

				_ => {}
			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule()?;

		Ok(_localctx)
	}
}
//------------------- execCicsStatement ----------------
pub type ExecCicsStatementContextAll<'input> = ExecCicsStatementContext<'input>;


pub type ExecCicsStatementContext<'input> = BaseParserRuleContext<'input,ExecCicsStatementContextExt<'input>>;

#[derive(Clone)]
pub struct ExecCicsStatementContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> CobolPreprocessorParserContext<'input> for ExecCicsStatementContext<'input>{}

impl<'input,'a> Listenable<dyn CobolPreprocessorListener<'input> + 'a> for ExecCicsStatementContext<'input>{
		fn enter(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.enter_every_rule(self)?;
			listener.enter_execCicsStatement(self);
			Ok(())
		}fn exit(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.exit_execCicsStatement(self);
			listener.exit_every_rule(self)?;
			Ok(())
		}
}

impl<'input> CustomRuleContext<'input> for ExecCicsStatementContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = CobolPreprocessorParserContextType;
	fn get_rule_index(&self) -> usize { RULE_execCicsStatement }
	//fn type_rule_index() -> usize where Self: Sized { RULE_execCicsStatement }
}
antlr4rust::tid!{ExecCicsStatementContextExt<'a>}

impl<'input> ExecCicsStatementContextExt<'input>{
	fn new(parent: Option<Rc<dyn CobolPreprocessorParserContext<'input> + 'input > >, invoking_state: i32) -> Rc<ExecCicsStatementContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,ExecCicsStatementContextExt{

				ph:PhantomData
			}),
		)
	}
}

pub trait ExecCicsStatementContextAttrs<'input>: CobolPreprocessorParserContext<'input> + BorrowMut<ExecCicsStatementContextExt<'input>>{

/// Retrieves first TerminalNode corresponding to token EXEC
/// Returns `None` if there is no child corresponding to token EXEC
fn EXEC(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_EXEC, 0)
}
/// Retrieves first TerminalNode corresponding to token CICS
/// Returns `None` if there is no child corresponding to token CICS
fn CICS(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_CICS, 0)
}
fn charData(&self) -> Option<Rc<CharDataContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
/// Retrieves first TerminalNode corresponding to token END_EXEC
/// Returns `None` if there is no child corresponding to token END_EXEC
fn END_EXEC(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_END_EXEC, 0)
}
/// Retrieves first TerminalNode corresponding to token DOT
/// Returns `None` if there is no child corresponding to token DOT
fn DOT(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_DOT, 0)
}

}

impl<'input> ExecCicsStatementContextAttrs<'input> for ExecCicsStatementContext<'input>{}

impl<'input, I> CobolPreprocessorParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	pub fn execCicsStatement(&mut self,)
	-> Result<Rc<ExecCicsStatementContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = ExecCicsStatementContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 8, RULE_execCicsStatement);
        let mut _localctx: Rc<ExecCicsStatementContextAll> = _localctx;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1)?;
			recog.base.enter_outer_alt(None, 1)?;
			{
			recog.base.set_state(447);
			recog.base.match_token(CobolPreprocessor_EXEC,&mut recog.err_handler)?;

			recog.base.set_state(448);
			recog.base.match_token(CobolPreprocessor_CICS,&mut recog.err_handler)?;

			/*InvokeRule charData*/
			recog.base.set_state(449);
			recog.charData()?;

			recog.base.set_state(450);
			recog.base.match_token(CobolPreprocessor_END_EXEC,&mut recog.err_handler)?;

			recog.base.set_state(452);
			recog.err_handler.sync(&mut recog.base)?;
			match  recog.interpreter.adaptive_predict(33,&mut recog.base)? {
				x if x == 1=>{
					{
					recog.base.set_state(451);
					recog.base.match_token(CobolPreprocessor_DOT,&mut recog.err_handler)?;

					}
				}

				_ => {}
			}
			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule()?;

		Ok(_localctx)
	}
}
//------------------- execSqlStatement ----------------
pub type ExecSqlStatementContextAll<'input> = ExecSqlStatementContext<'input>;


pub type ExecSqlStatementContext<'input> = BaseParserRuleContext<'input,ExecSqlStatementContextExt<'input>>;

#[derive(Clone)]
pub struct ExecSqlStatementContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> CobolPreprocessorParserContext<'input> for ExecSqlStatementContext<'input>{}

impl<'input,'a> Listenable<dyn CobolPreprocessorListener<'input> + 'a> for ExecSqlStatementContext<'input>{
		fn enter(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.enter_every_rule(self)?;
			listener.enter_execSqlStatement(self);
			Ok(())
		}fn exit(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.exit_execSqlStatement(self);
			listener.exit_every_rule(self)?;
			Ok(())
		}
}

impl<'input> CustomRuleContext<'input> for ExecSqlStatementContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = CobolPreprocessorParserContextType;
	fn get_rule_index(&self) -> usize { RULE_execSqlStatement }
	//fn type_rule_index() -> usize where Self: Sized { RULE_execSqlStatement }
}
antlr4rust::tid!{ExecSqlStatementContextExt<'a>}

impl<'input> ExecSqlStatementContextExt<'input>{
	fn new(parent: Option<Rc<dyn CobolPreprocessorParserContext<'input> + 'input > >, invoking_state: i32) -> Rc<ExecSqlStatementContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,ExecSqlStatementContextExt{

				ph:PhantomData
			}),
		)
	}
}

pub trait ExecSqlStatementContextAttrs<'input>: CobolPreprocessorParserContext<'input> + BorrowMut<ExecSqlStatementContextExt<'input>>{

/// Retrieves first TerminalNode corresponding to token EXEC
/// Returns `None` if there is no child corresponding to token EXEC
fn EXEC(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_EXEC, 0)
}
/// Retrieves first TerminalNode corresponding to token SQL
/// Returns `None` if there is no child corresponding to token SQL
fn SQL(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_SQL, 0)
}
fn charDataSql(&self) -> Option<Rc<CharDataSqlContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
/// Retrieves first TerminalNode corresponding to token END_EXEC
/// Returns `None` if there is no child corresponding to token END_EXEC
fn END_EXEC(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_END_EXEC, 0)
}
/// Retrieves first TerminalNode corresponding to token DOT
/// Returns `None` if there is no child corresponding to token DOT
fn DOT(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_DOT, 0)
}

}

impl<'input> ExecSqlStatementContextAttrs<'input> for ExecSqlStatementContext<'input>{}

impl<'input, I> CobolPreprocessorParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	pub fn execSqlStatement(&mut self,)
	-> Result<Rc<ExecSqlStatementContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = ExecSqlStatementContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 10, RULE_execSqlStatement);
        let mut _localctx: Rc<ExecSqlStatementContextAll> = _localctx;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1)?;
			recog.base.enter_outer_alt(None, 1)?;
			{
			recog.base.set_state(454);
			recog.base.match_token(CobolPreprocessor_EXEC,&mut recog.err_handler)?;

			recog.base.set_state(455);
			recog.base.match_token(CobolPreprocessor_SQL,&mut recog.err_handler)?;

			/*InvokeRule charDataSql*/
			recog.base.set_state(456);
			recog.charDataSql()?;

			recog.base.set_state(457);
			recog.base.match_token(CobolPreprocessor_END_EXEC,&mut recog.err_handler)?;

			recog.base.set_state(459);
			recog.err_handler.sync(&mut recog.base)?;
			match  recog.interpreter.adaptive_predict(34,&mut recog.base)? {
				x if x == 1=>{
					{
					recog.base.set_state(458);
					recog.base.match_token(CobolPreprocessor_DOT,&mut recog.err_handler)?;

					}
				}

				_ => {}
			}
			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule()?;

		Ok(_localctx)
	}
}
//------------------- execSqlImsStatement ----------------
pub type ExecSqlImsStatementContextAll<'input> = ExecSqlImsStatementContext<'input>;


pub type ExecSqlImsStatementContext<'input> = BaseParserRuleContext<'input,ExecSqlImsStatementContextExt<'input>>;

#[derive(Clone)]
pub struct ExecSqlImsStatementContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> CobolPreprocessorParserContext<'input> for ExecSqlImsStatementContext<'input>{}

impl<'input,'a> Listenable<dyn CobolPreprocessorListener<'input> + 'a> for ExecSqlImsStatementContext<'input>{
		fn enter(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.enter_every_rule(self)?;
			listener.enter_execSqlImsStatement(self);
			Ok(())
		}fn exit(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.exit_execSqlImsStatement(self);
			listener.exit_every_rule(self)?;
			Ok(())
		}
}

impl<'input> CustomRuleContext<'input> for ExecSqlImsStatementContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = CobolPreprocessorParserContextType;
	fn get_rule_index(&self) -> usize { RULE_execSqlImsStatement }
	//fn type_rule_index() -> usize where Self: Sized { RULE_execSqlImsStatement }
}
antlr4rust::tid!{ExecSqlImsStatementContextExt<'a>}

impl<'input> ExecSqlImsStatementContextExt<'input>{
	fn new(parent: Option<Rc<dyn CobolPreprocessorParserContext<'input> + 'input > >, invoking_state: i32) -> Rc<ExecSqlImsStatementContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,ExecSqlImsStatementContextExt{

				ph:PhantomData
			}),
		)
	}
}

pub trait ExecSqlImsStatementContextAttrs<'input>: CobolPreprocessorParserContext<'input> + BorrowMut<ExecSqlImsStatementContextExt<'input>>{

/// Retrieves first TerminalNode corresponding to token EXEC
/// Returns `None` if there is no child corresponding to token EXEC
fn EXEC(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_EXEC, 0)
}
/// Retrieves first TerminalNode corresponding to token SQLIMS
/// Returns `None` if there is no child corresponding to token SQLIMS
fn SQLIMS(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_SQLIMS, 0)
}
fn charData(&self) -> Option<Rc<CharDataContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
/// Retrieves first TerminalNode corresponding to token END_EXEC
/// Returns `None` if there is no child corresponding to token END_EXEC
fn END_EXEC(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_END_EXEC, 0)
}
/// Retrieves first TerminalNode corresponding to token DOT
/// Returns `None` if there is no child corresponding to token DOT
fn DOT(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_DOT, 0)
}

}

impl<'input> ExecSqlImsStatementContextAttrs<'input> for ExecSqlImsStatementContext<'input>{}

impl<'input, I> CobolPreprocessorParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	pub fn execSqlImsStatement(&mut self,)
	-> Result<Rc<ExecSqlImsStatementContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = ExecSqlImsStatementContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 12, RULE_execSqlImsStatement);
        let mut _localctx: Rc<ExecSqlImsStatementContextAll> = _localctx;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1)?;
			recog.base.enter_outer_alt(None, 1)?;
			{
			recog.base.set_state(461);
			recog.base.match_token(CobolPreprocessor_EXEC,&mut recog.err_handler)?;

			recog.base.set_state(462);
			recog.base.match_token(CobolPreprocessor_SQLIMS,&mut recog.err_handler)?;

			/*InvokeRule charData*/
			recog.base.set_state(463);
			recog.charData()?;

			recog.base.set_state(464);
			recog.base.match_token(CobolPreprocessor_END_EXEC,&mut recog.err_handler)?;

			recog.base.set_state(466);
			recog.err_handler.sync(&mut recog.base)?;
			match  recog.interpreter.adaptive_predict(35,&mut recog.base)? {
				x if x == 1=>{
					{
					recog.base.set_state(465);
					recog.base.match_token(CobolPreprocessor_DOT,&mut recog.err_handler)?;

					}
				}

				_ => {}
			}
			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule()?;

		Ok(_localctx)
	}
}
//------------------- copyStatement ----------------
pub type CopyStatementContextAll<'input> = CopyStatementContext<'input>;


pub type CopyStatementContext<'input> = BaseParserRuleContext<'input,CopyStatementContextExt<'input>>;

#[derive(Clone)]
pub struct CopyStatementContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> CobolPreprocessorParserContext<'input> for CopyStatementContext<'input>{}

impl<'input,'a> Listenable<dyn CobolPreprocessorListener<'input> + 'a> for CopyStatementContext<'input>{
		fn enter(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.enter_every_rule(self)?;
			listener.enter_copyStatement(self);
			Ok(())
		}fn exit(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.exit_copyStatement(self);
			listener.exit_every_rule(self)?;
			Ok(())
		}
}

impl<'input> CustomRuleContext<'input> for CopyStatementContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = CobolPreprocessorParserContextType;
	fn get_rule_index(&self) -> usize { RULE_copyStatement }
	//fn type_rule_index() -> usize where Self: Sized { RULE_copyStatement }
}
antlr4rust::tid!{CopyStatementContextExt<'a>}

impl<'input> CopyStatementContextExt<'input>{
	fn new(parent: Option<Rc<dyn CobolPreprocessorParserContext<'input> + 'input > >, invoking_state: i32) -> Rc<CopyStatementContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,CopyStatementContextExt{

				ph:PhantomData
			}),
		)
	}
}

pub trait CopyStatementContextAttrs<'input>: CobolPreprocessorParserContext<'input> + BorrowMut<CopyStatementContextExt<'input>>{

/// Retrieves first TerminalNode corresponding to token COPY
/// Returns `None` if there is no child corresponding to token COPY
fn COPY(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_COPY, 0)
}
fn copySource(&self) -> Option<Rc<CopySourceContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
/// Retrieves first TerminalNode corresponding to token DOT
/// Returns `None` if there is no child corresponding to token DOT
fn DOT(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_DOT, 0)
}
/// Retrieves all `TerminalNode`s corresponding to token NEWLINE in current rule
fn NEWLINE_all(&self) -> Vec<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>>  where Self:Sized{
	self.children_of_type()
}
/// Retrieves 'i's TerminalNode corresponding to token NEWLINE, starting from 0.
/// Returns `None` if number of children corresponding to token NEWLINE is less or equal than `i`.
fn NEWLINE(&self, i: usize) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NEWLINE, i)
}
fn directoryPhrase_all(&self) ->  Vec<Rc<DirectoryPhraseContextAll<'input>>> where Self:Sized{
	self.children_of_type()
}
fn directoryPhrase(&self, i: usize) -> Option<Rc<DirectoryPhraseContextAll<'input>>> where Self:Sized{
	self.child_of_type(i)
}
fn familyPhrase_all(&self) ->  Vec<Rc<FamilyPhraseContextAll<'input>>> where Self:Sized{
	self.children_of_type()
}
fn familyPhrase(&self, i: usize) -> Option<Rc<FamilyPhraseContextAll<'input>>> where Self:Sized{
	self.child_of_type(i)
}
fn replacingPhrase_all(&self) ->  Vec<Rc<ReplacingPhraseContextAll<'input>>> where Self:Sized{
	self.children_of_type()
}
fn replacingPhrase(&self, i: usize) -> Option<Rc<ReplacingPhraseContextAll<'input>>> where Self:Sized{
	self.child_of_type(i)
}
/// Retrieves all `TerminalNode`s corresponding to token SUPPRESS in current rule
fn SUPPRESS_all(&self) -> Vec<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>>  where Self:Sized{
	self.children_of_type()
}
/// Retrieves 'i's TerminalNode corresponding to token SUPPRESS, starting from 0.
/// Returns `None` if number of children corresponding to token SUPPRESS is less or equal than `i`.
fn SUPPRESS(&self, i: usize) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_SUPPRESS, i)
}

}

impl<'input> CopyStatementContextAttrs<'input> for CopyStatementContext<'input>{}

impl<'input, I> CobolPreprocessorParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	pub fn copyStatement(&mut self,)
	-> Result<Rc<CopyStatementContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = CopyStatementContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 14, RULE_copyStatement);
        let mut _localctx: Rc<CopyStatementContextAll> = _localctx;
		let mut _la: i32 = -1;
		let result: Result<(), ANTLRError> = (|| {

			let mut _alt: i32;
			//recog.base.enter_outer_alt(_localctx.clone(), 1)?;
			recog.base.enter_outer_alt(None, 1)?;
			{
			recog.base.set_state(468);
			recog.base.match_token(CobolPreprocessor_COPY,&mut recog.err_handler)?;

			/*InvokeRule copySource*/
			recog.base.set_state(469);
			recog.copySource()?;

			recog.base.set_state(484);
			recog.err_handler.sync(&mut recog.base)?;
			_alt = recog.interpreter.adaptive_predict(38,&mut recog.base)?;
			while { _alt!=2 && _alt!=INVALID_ALT } {
				if _alt==1 {
					{
					{
					recog.base.set_state(473);
					recog.err_handler.sync(&mut recog.base)?;
					_la = recog.base.input.la(1);
					while _la==CobolPreprocessor_NEWLINE {
						{
						{
						recog.base.set_state(470);
						recog.base.match_token(CobolPreprocessor_NEWLINE,&mut recog.err_handler)?;

						}
						}
						recog.base.set_state(475);
						recog.err_handler.sync(&mut recog.base)?;
						_la = recog.base.input.la(1);
					}
					recog.base.set_state(480);
					recog.err_handler.sync(&mut recog.base)?;
					match recog.base.input.la(1) {
					CobolPreprocessor_IN |CobolPreprocessor_OF 
						=> {
							{
							/*InvokeRule directoryPhrase*/
							recog.base.set_state(476);
							recog.directoryPhrase()?;

							}
						}

					CobolPreprocessor_ON 
						=> {
							{
							/*InvokeRule familyPhrase*/
							recog.base.set_state(477);
							recog.familyPhrase()?;

							}
						}

					CobolPreprocessor_REPLACING 
						=> {
							{
							/*InvokeRule replacingPhrase*/
							recog.base.set_state(478);
							recog.replacingPhrase()?;

							}
						}

					CobolPreprocessor_SUPPRESS 
						=> {
							{
							recog.base.set_state(479);
							recog.base.match_token(CobolPreprocessor_SUPPRESS,&mut recog.err_handler)?;

							}
						}

						_ => Err(ANTLRError::NoAltError(NoViableAltError::new(&mut recog.base)))?
					}
					}
					} 
				}
				recog.base.set_state(486);
				recog.err_handler.sync(&mut recog.base)?;
				_alt = recog.interpreter.adaptive_predict(38,&mut recog.base)?;
			}
			recog.base.set_state(490);
			recog.err_handler.sync(&mut recog.base)?;
			_la = recog.base.input.la(1);
			while _la==CobolPreprocessor_NEWLINE {
				{
				{
				recog.base.set_state(487);
				recog.base.match_token(CobolPreprocessor_NEWLINE,&mut recog.err_handler)?;

				}
				}
				recog.base.set_state(492);
				recog.err_handler.sync(&mut recog.base)?;
				_la = recog.base.input.la(1);
			}
			recog.base.set_state(493);
			recog.base.match_token(CobolPreprocessor_DOT,&mut recog.err_handler)?;

			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule()?;

		Ok(_localctx)
	}
}
//------------------- copySource ----------------
pub type CopySourceContextAll<'input> = CopySourceContext<'input>;


pub type CopySourceContext<'input> = BaseParserRuleContext<'input,CopySourceContextExt<'input>>;

#[derive(Clone)]
pub struct CopySourceContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> CobolPreprocessorParserContext<'input> for CopySourceContext<'input>{}

impl<'input,'a> Listenable<dyn CobolPreprocessorListener<'input> + 'a> for CopySourceContext<'input>{
		fn enter(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.enter_every_rule(self)?;
			listener.enter_copySource(self);
			Ok(())
		}fn exit(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.exit_copySource(self);
			listener.exit_every_rule(self)?;
			Ok(())
		}
}

impl<'input> CustomRuleContext<'input> for CopySourceContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = CobolPreprocessorParserContextType;
	fn get_rule_index(&self) -> usize { RULE_copySource }
	//fn type_rule_index() -> usize where Self: Sized { RULE_copySource }
}
antlr4rust::tid!{CopySourceContextExt<'a>}

impl<'input> CopySourceContextExt<'input>{
	fn new(parent: Option<Rc<dyn CobolPreprocessorParserContext<'input> + 'input > >, invoking_state: i32) -> Rc<CopySourceContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,CopySourceContextExt{

				ph:PhantomData
			}),
		)
	}
}

pub trait CopySourceContextAttrs<'input>: CobolPreprocessorParserContext<'input> + BorrowMut<CopySourceContextExt<'input>>{

fn literal(&self) -> Option<Rc<LiteralContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
fn cobolWord(&self) -> Option<Rc<CobolWordContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
fn filename(&self) -> Option<Rc<FilenameContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
fn copyLibrary(&self) -> Option<Rc<CopyLibraryContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
/// Retrieves first TerminalNode corresponding to token OF
/// Returns `None` if there is no child corresponding to token OF
fn OF(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_OF, 0)
}
/// Retrieves first TerminalNode corresponding to token IN
/// Returns `None` if there is no child corresponding to token IN
fn IN(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_IN, 0)
}

}

impl<'input> CopySourceContextAttrs<'input> for CopySourceContext<'input>{}

impl<'input, I> CobolPreprocessorParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	pub fn copySource(&mut self,)
	-> Result<Rc<CopySourceContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = CopySourceContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 16, RULE_copySource);
        let mut _localctx: Rc<CopySourceContextAll> = _localctx;
		let mut _la: i32 = -1;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1)?;
			recog.base.enter_outer_alt(None, 1)?;
			{
			recog.base.set_state(498);
			recog.err_handler.sync(&mut recog.base)?;
			match recog.base.input.la(1) {
			CobolPreprocessor_NONNUMERICLITERAL |CobolPreprocessor_NUMERICLITERAL 
				=> {
					{
					/*InvokeRule literal*/
					recog.base.set_state(495);
					recog.literal()?;

					}
				}

			CobolPreprocessor_ADATA |CobolPreprocessor_ADV |CobolPreprocessor_ALIAS |
			CobolPreprocessor_ANSI |CobolPreprocessor_ANY |CobolPreprocessor_APOST |
			CobolPreprocessor_AR |CobolPreprocessor_ARITH |CobolPreprocessor_AUTO |
			CobolPreprocessor_AWO |CobolPreprocessor_BIN |CobolPreprocessor_BLOCK0 |
			CobolPreprocessor_BUF |CobolPreprocessor_BUFSIZE |CobolPreprocessor_BY |
			CobolPreprocessor_CBL |CobolPreprocessor_CBLCARD |CobolPreprocessor_CO |
			CobolPreprocessor_COBOL2 |CobolPreprocessor_COBOL3 |CobolPreprocessor_CODEPAGE |
			CobolPreprocessor_COMPAT |CobolPreprocessor_COMPILE |CobolPreprocessor_CP |
			CobolPreprocessor_CPP |CobolPreprocessor_CPSM |CobolPreprocessor_CS |
			CobolPreprocessor_CURR |CobolPreprocessor_CURRENCY |CobolPreprocessor_DATA |
			CobolPreprocessor_DATEPROC |CobolPreprocessor_DBCS |CobolPreprocessor_DD |
			CobolPreprocessor_DEBUG |CobolPreprocessor_DECK |CobolPreprocessor_DIAGTRUNC |
			CobolPreprocessor_DLI |CobolPreprocessor_DLL |CobolPreprocessor_DP |CobolPreprocessor_DTR |
			CobolPreprocessor_DU |CobolPreprocessor_DUMP |CobolPreprocessor_DYN |
			CobolPreprocessor_DYNAM |CobolPreprocessor_EDF |CobolPreprocessor_EJECT |
			CobolPreprocessor_EJPD |CobolPreprocessor_EN |CobolPreprocessor_ENGLISH |
			CobolPreprocessor_EPILOG |CobolPreprocessor_EXCI |CobolPreprocessor_EXIT |
			CobolPreprocessor_EXP |CobolPreprocessor_EXPORTALL |CobolPreprocessor_EXTEND |
			CobolPreprocessor_FASTSRT |CobolPreprocessor_FLAG |CobolPreprocessor_FLAGSTD |
			CobolPreprocessor_FSRT |CobolPreprocessor_FULL |CobolPreprocessor_GDS |
			CobolPreprocessor_GRAPHIC |CobolPreprocessor_HOOK |CobolPreprocessor_IN |
			CobolPreprocessor_INTDATE |CobolPreprocessor_JA |CobolPreprocessor_JP |
			CobolPreprocessor_KA |CobolPreprocessor_LANG |CobolPreprocessor_LANGUAGE |
			CobolPreprocessor_LC |CobolPreprocessor_LENGTH |CobolPreprocessor_LIB |
			CobolPreprocessor_LILIAN |CobolPreprocessor_LIN |CobolPreprocessor_LINECOUNT |
			CobolPreprocessor_LINKAGE |CobolPreprocessor_LIST |CobolPreprocessor_LM |
			CobolPreprocessor_LONGMIXED |CobolPreprocessor_LONGUPPER |CobolPreprocessor_LU |
			CobolPreprocessor_MAP |CobolPreprocessor_MARGINS |CobolPreprocessor_MAX |
			CobolPreprocessor_MD |CobolPreprocessor_MDECK |CobolPreprocessor_MIG |
			CobolPreprocessor_MIXED |CobolPreprocessor_NAME |CobolPreprocessor_NAT |
			CobolPreprocessor_NATIONAL |CobolPreprocessor_NATLANG |CobolPreprocessor_NN |
			CobolPreprocessor_NO |CobolPreprocessor_NOADATA |CobolPreprocessor_NOADV |
			CobolPreprocessor_NOALIAS |CobolPreprocessor_NOAWO |CobolPreprocessor_NOBLOCK0 |
			CobolPreprocessor_NOC |CobolPreprocessor_NOCBLCARD |CobolPreprocessor_NOCICS |
			CobolPreprocessor_NOCMPR2 |CobolPreprocessor_NOCOMPILE |CobolPreprocessor_NOCPSM |
			CobolPreprocessor_NOCURR |CobolPreprocessor_NOCURRENCY |CobolPreprocessor_NOD |
			CobolPreprocessor_NODATEPROC |CobolPreprocessor_NODBCS |CobolPreprocessor_NODE |
			CobolPreprocessor_NODEBUG |CobolPreprocessor_NODECK |CobolPreprocessor_NODIAGTRUNC |
			CobolPreprocessor_NODLL |CobolPreprocessor_NODU |CobolPreprocessor_NODUMP |
			CobolPreprocessor_NODP |CobolPreprocessor_NODTR |CobolPreprocessor_NODYN |
			CobolPreprocessor_NODYNAM |CobolPreprocessor_NOEDF |CobolPreprocessor_NOEJPD |
			CobolPreprocessor_NOEPILOG |CobolPreprocessor_NOEXIT |CobolPreprocessor_NOEXP |
			CobolPreprocessor_NOEXPORTALL |CobolPreprocessor_NOF |CobolPreprocessor_NOFASTSRT |
			CobolPreprocessor_NOFEPI |CobolPreprocessor_NOFLAG |CobolPreprocessor_NOFLAGMIG |
			CobolPreprocessor_NOFLAGSTD |CobolPreprocessor_NOFSRT |CobolPreprocessor_NOGRAPHIC |
			CobolPreprocessor_NOHOOK |CobolPreprocessor_NOLENGTH |CobolPreprocessor_NOLIB |
			CobolPreprocessor_NOLINKAGE |CobolPreprocessor_NOLIST |CobolPreprocessor_NOMAP |
			CobolPreprocessor_NOMD |CobolPreprocessor_NOMDECK |CobolPreprocessor_NONAME |
			CobolPreprocessor_NONUM |CobolPreprocessor_NONUMBER |CobolPreprocessor_NOOBJ |
			CobolPreprocessor_NOOBJECT |CobolPreprocessor_NOOFF |CobolPreprocessor_NOOFFSET |
			CobolPreprocessor_NOOPSEQUENCE |CobolPreprocessor_NOOPT |CobolPreprocessor_NOOPTIMIZE |
			CobolPreprocessor_NOOPTIONS |CobolPreprocessor_NOP |CobolPreprocessor_NOPFD |
			CobolPreprocessor_NOPROLOG |CobolPreprocessor_NORENT |CobolPreprocessor_NOS |
			CobolPreprocessor_NOSEP |CobolPreprocessor_NOSEPARATE |CobolPreprocessor_NOSEQ |
			CobolPreprocessor_NOSOURCE |CobolPreprocessor_NOSPIE |CobolPreprocessor_NOSQL |
			CobolPreprocessor_NOSQLC |CobolPreprocessor_NOSQLCCSID |CobolPreprocessor_NOSSR |
			CobolPreprocessor_NOSSRANGE |CobolPreprocessor_NOSTDTRUNC |CobolPreprocessor_NOSEQUENCE |
			CobolPreprocessor_NOTERM |CobolPreprocessor_NOTERMINAL |CobolPreprocessor_NOTEST |
			CobolPreprocessor_NOTHREAD |CobolPreprocessor_NOTRIG |CobolPreprocessor_NOVBREF |
			CobolPreprocessor_NOWORD |CobolPreprocessor_NOX |CobolPreprocessor_NOXREF |
			CobolPreprocessor_NOZWB |CobolPreprocessor_NS |CobolPreprocessor_NSEQ |
			CobolPreprocessor_NSYMBOL |CobolPreprocessor_NUM |CobolPreprocessor_NUMBER |
			CobolPreprocessor_NUMPROC |CobolPreprocessor_OBJ |CobolPreprocessor_OBJECT |
			CobolPreprocessor_OF |CobolPreprocessor_OFF |CobolPreprocessor_OFFSET |
			CobolPreprocessor_ON |CobolPreprocessor_OP |CobolPreprocessor_OPMARGINS |
			CobolPreprocessor_OPSEQUENCE |CobolPreprocessor_OPT |CobolPreprocessor_OPTFILE |
			CobolPreprocessor_OPTIMIZE |CobolPreprocessor_OPTIONS |CobolPreprocessor_OUT |
			CobolPreprocessor_OUTDD |CobolPreprocessor_PFD |CobolPreprocessor_PPTDBG |
			CobolPreprocessor_PGMN |CobolPreprocessor_PGMNAME |CobolPreprocessor_PROCESS |
			CobolPreprocessor_PROLOG |CobolPreprocessor_QUOTE |CobolPreprocessor_RENT |
			CobolPreprocessor_REPLACING |CobolPreprocessor_RMODE |CobolPreprocessor_SEP |
			CobolPreprocessor_SEPARATE |CobolPreprocessor_SEQ |CobolPreprocessor_SEQUENCE |
			CobolPreprocessor_SHORT |CobolPreprocessor_SIZE |CobolPreprocessor_SOURCE |
			CobolPreprocessor_SP |CobolPreprocessor_SPACE |CobolPreprocessor_SPIE |
			CobolPreprocessor_SQL |CobolPreprocessor_SQLC |CobolPreprocessor_SQLCCSID |
			CobolPreprocessor_SS |CobolPreprocessor_SSR |CobolPreprocessor_SSRANGE |
			CobolPreprocessor_STD |CobolPreprocessor_SYSEIB |CobolPreprocessor_SZ |
			CobolPreprocessor_TERM |CobolPreprocessor_TERMINAL |CobolPreprocessor_TEST |
			CobolPreprocessor_THREAD |CobolPreprocessor_TITLE |CobolPreprocessor_TRIG |
			CobolPreprocessor_TRUNC |CobolPreprocessor_UE |CobolPreprocessor_UPPER |
			CobolPreprocessor_VBREF |CobolPreprocessor_WD |CobolPreprocessor_XMLPARSE |
			CobolPreprocessor_XMLSS |CobolPreprocessor_XOPTS |CobolPreprocessor_XREF |
			CobolPreprocessor_YEARWINDOW |CobolPreprocessor_YW |CobolPreprocessor_ZWB |
			CobolPreprocessor_C_CHAR |CobolPreprocessor_D_CHAR |CobolPreprocessor_E_CHAR |
			CobolPreprocessor_F_CHAR |CobolPreprocessor_H_CHAR |CobolPreprocessor_I_CHAR |
			CobolPreprocessor_M_CHAR |CobolPreprocessor_N_CHAR |CobolPreprocessor_Q_CHAR |
			CobolPreprocessor_S_CHAR |CobolPreprocessor_U_CHAR |CobolPreprocessor_W_CHAR |
			CobolPreprocessor_X_CHAR |CobolPreprocessor_COMMACHAR |CobolPreprocessor_IDENTIFIER 
				=> {
					{
					/*InvokeRule cobolWord*/
					recog.base.set_state(496);
					recog.cobolWord()?;

					}
				}

			CobolPreprocessor_FILENAME 
				=> {
					{
					/*InvokeRule filename*/
					recog.base.set_state(497);
					recog.filename()?;

					}
				}

				_ => Err(ANTLRError::NoAltError(NoViableAltError::new(&mut recog.base)))?
			}
			recog.base.set_state(502);
			recog.err_handler.sync(&mut recog.base)?;
			match  recog.interpreter.adaptive_predict(41,&mut recog.base)? {
				x if x == 1=>{
					{
					recog.base.set_state(500);
					_la = recog.base.input.la(1);
					if { !(_la==CobolPreprocessor_IN || _la==CobolPreprocessor_OF) } {
						recog.err_handler.recover_inline(&mut recog.base)?;

					}
					else {
						if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler);
					}
					/*InvokeRule copyLibrary*/
					recog.base.set_state(501);
					recog.copyLibrary()?;

					}
				}

				_ => {}
			}
			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule()?;

		Ok(_localctx)
	}
}
//------------------- copyLibrary ----------------
pub type CopyLibraryContextAll<'input> = CopyLibraryContext<'input>;


pub type CopyLibraryContext<'input> = BaseParserRuleContext<'input,CopyLibraryContextExt<'input>>;

#[derive(Clone)]
pub struct CopyLibraryContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> CobolPreprocessorParserContext<'input> for CopyLibraryContext<'input>{}

impl<'input,'a> Listenable<dyn CobolPreprocessorListener<'input> + 'a> for CopyLibraryContext<'input>{
		fn enter(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.enter_every_rule(self)?;
			listener.enter_copyLibrary(self);
			Ok(())
		}fn exit(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.exit_copyLibrary(self);
			listener.exit_every_rule(self)?;
			Ok(())
		}
}

impl<'input> CustomRuleContext<'input> for CopyLibraryContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = CobolPreprocessorParserContextType;
	fn get_rule_index(&self) -> usize { RULE_copyLibrary }
	//fn type_rule_index() -> usize where Self: Sized { RULE_copyLibrary }
}
antlr4rust::tid!{CopyLibraryContextExt<'a>}

impl<'input> CopyLibraryContextExt<'input>{
	fn new(parent: Option<Rc<dyn CobolPreprocessorParserContext<'input> + 'input > >, invoking_state: i32) -> Rc<CopyLibraryContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,CopyLibraryContextExt{

				ph:PhantomData
			}),
		)
	}
}

pub trait CopyLibraryContextAttrs<'input>: CobolPreprocessorParserContext<'input> + BorrowMut<CopyLibraryContextExt<'input>>{

fn literal(&self) -> Option<Rc<LiteralContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
fn cobolWord(&self) -> Option<Rc<CobolWordContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}

}

impl<'input> CopyLibraryContextAttrs<'input> for CopyLibraryContext<'input>{}

impl<'input, I> CobolPreprocessorParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	pub fn copyLibrary(&mut self,)
	-> Result<Rc<CopyLibraryContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = CopyLibraryContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 18, RULE_copyLibrary);
        let mut _localctx: Rc<CopyLibraryContextAll> = _localctx;
		let result: Result<(), ANTLRError> = (|| {

			recog.base.set_state(506);
			recog.err_handler.sync(&mut recog.base)?;
			match recog.base.input.la(1) {
			CobolPreprocessor_NONNUMERICLITERAL |CobolPreprocessor_NUMERICLITERAL 
				=> {
					//recog.base.enter_outer_alt(_localctx.clone(), 1)?;
					recog.base.enter_outer_alt(None, 1)?;
					{
					/*InvokeRule literal*/
					recog.base.set_state(504);
					recog.literal()?;

					}
				}

			CobolPreprocessor_ADATA |CobolPreprocessor_ADV |CobolPreprocessor_ALIAS |
			CobolPreprocessor_ANSI |CobolPreprocessor_ANY |CobolPreprocessor_APOST |
			CobolPreprocessor_AR |CobolPreprocessor_ARITH |CobolPreprocessor_AUTO |
			CobolPreprocessor_AWO |CobolPreprocessor_BIN |CobolPreprocessor_BLOCK0 |
			CobolPreprocessor_BUF |CobolPreprocessor_BUFSIZE |CobolPreprocessor_BY |
			CobolPreprocessor_CBL |CobolPreprocessor_CBLCARD |CobolPreprocessor_CO |
			CobolPreprocessor_COBOL2 |CobolPreprocessor_COBOL3 |CobolPreprocessor_CODEPAGE |
			CobolPreprocessor_COMPAT |CobolPreprocessor_COMPILE |CobolPreprocessor_CP |
			CobolPreprocessor_CPP |CobolPreprocessor_CPSM |CobolPreprocessor_CS |
			CobolPreprocessor_CURR |CobolPreprocessor_CURRENCY |CobolPreprocessor_DATA |
			CobolPreprocessor_DATEPROC |CobolPreprocessor_DBCS |CobolPreprocessor_DD |
			CobolPreprocessor_DEBUG |CobolPreprocessor_DECK |CobolPreprocessor_DIAGTRUNC |
			CobolPreprocessor_DLI |CobolPreprocessor_DLL |CobolPreprocessor_DP |CobolPreprocessor_DTR |
			CobolPreprocessor_DU |CobolPreprocessor_DUMP |CobolPreprocessor_DYN |
			CobolPreprocessor_DYNAM |CobolPreprocessor_EDF |CobolPreprocessor_EJECT |
			CobolPreprocessor_EJPD |CobolPreprocessor_EN |CobolPreprocessor_ENGLISH |
			CobolPreprocessor_EPILOG |CobolPreprocessor_EXCI |CobolPreprocessor_EXIT |
			CobolPreprocessor_EXP |CobolPreprocessor_EXPORTALL |CobolPreprocessor_EXTEND |
			CobolPreprocessor_FASTSRT |CobolPreprocessor_FLAG |CobolPreprocessor_FLAGSTD |
			CobolPreprocessor_FSRT |CobolPreprocessor_FULL |CobolPreprocessor_GDS |
			CobolPreprocessor_GRAPHIC |CobolPreprocessor_HOOK |CobolPreprocessor_IN |
			CobolPreprocessor_INTDATE |CobolPreprocessor_JA |CobolPreprocessor_JP |
			CobolPreprocessor_KA |CobolPreprocessor_LANG |CobolPreprocessor_LANGUAGE |
			CobolPreprocessor_LC |CobolPreprocessor_LENGTH |CobolPreprocessor_LIB |
			CobolPreprocessor_LILIAN |CobolPreprocessor_LIN |CobolPreprocessor_LINECOUNT |
			CobolPreprocessor_LINKAGE |CobolPreprocessor_LIST |CobolPreprocessor_LM |
			CobolPreprocessor_LONGMIXED |CobolPreprocessor_LONGUPPER |CobolPreprocessor_LU |
			CobolPreprocessor_MAP |CobolPreprocessor_MARGINS |CobolPreprocessor_MAX |
			CobolPreprocessor_MD |CobolPreprocessor_MDECK |CobolPreprocessor_MIG |
			CobolPreprocessor_MIXED |CobolPreprocessor_NAME |CobolPreprocessor_NAT |
			CobolPreprocessor_NATIONAL |CobolPreprocessor_NATLANG |CobolPreprocessor_NN |
			CobolPreprocessor_NO |CobolPreprocessor_NOADATA |CobolPreprocessor_NOADV |
			CobolPreprocessor_NOALIAS |CobolPreprocessor_NOAWO |CobolPreprocessor_NOBLOCK0 |
			CobolPreprocessor_NOC |CobolPreprocessor_NOCBLCARD |CobolPreprocessor_NOCICS |
			CobolPreprocessor_NOCMPR2 |CobolPreprocessor_NOCOMPILE |CobolPreprocessor_NOCPSM |
			CobolPreprocessor_NOCURR |CobolPreprocessor_NOCURRENCY |CobolPreprocessor_NOD |
			CobolPreprocessor_NODATEPROC |CobolPreprocessor_NODBCS |CobolPreprocessor_NODE |
			CobolPreprocessor_NODEBUG |CobolPreprocessor_NODECK |CobolPreprocessor_NODIAGTRUNC |
			CobolPreprocessor_NODLL |CobolPreprocessor_NODU |CobolPreprocessor_NODUMP |
			CobolPreprocessor_NODP |CobolPreprocessor_NODTR |CobolPreprocessor_NODYN |
			CobolPreprocessor_NODYNAM |CobolPreprocessor_NOEDF |CobolPreprocessor_NOEJPD |
			CobolPreprocessor_NOEPILOG |CobolPreprocessor_NOEXIT |CobolPreprocessor_NOEXP |
			CobolPreprocessor_NOEXPORTALL |CobolPreprocessor_NOF |CobolPreprocessor_NOFASTSRT |
			CobolPreprocessor_NOFEPI |CobolPreprocessor_NOFLAG |CobolPreprocessor_NOFLAGMIG |
			CobolPreprocessor_NOFLAGSTD |CobolPreprocessor_NOFSRT |CobolPreprocessor_NOGRAPHIC |
			CobolPreprocessor_NOHOOK |CobolPreprocessor_NOLENGTH |CobolPreprocessor_NOLIB |
			CobolPreprocessor_NOLINKAGE |CobolPreprocessor_NOLIST |CobolPreprocessor_NOMAP |
			CobolPreprocessor_NOMD |CobolPreprocessor_NOMDECK |CobolPreprocessor_NONAME |
			CobolPreprocessor_NONUM |CobolPreprocessor_NONUMBER |CobolPreprocessor_NOOBJ |
			CobolPreprocessor_NOOBJECT |CobolPreprocessor_NOOFF |CobolPreprocessor_NOOFFSET |
			CobolPreprocessor_NOOPSEQUENCE |CobolPreprocessor_NOOPT |CobolPreprocessor_NOOPTIMIZE |
			CobolPreprocessor_NOOPTIONS |CobolPreprocessor_NOP |CobolPreprocessor_NOPFD |
			CobolPreprocessor_NOPROLOG |CobolPreprocessor_NORENT |CobolPreprocessor_NOS |
			CobolPreprocessor_NOSEP |CobolPreprocessor_NOSEPARATE |CobolPreprocessor_NOSEQ |
			CobolPreprocessor_NOSOURCE |CobolPreprocessor_NOSPIE |CobolPreprocessor_NOSQL |
			CobolPreprocessor_NOSQLC |CobolPreprocessor_NOSQLCCSID |CobolPreprocessor_NOSSR |
			CobolPreprocessor_NOSSRANGE |CobolPreprocessor_NOSTDTRUNC |CobolPreprocessor_NOSEQUENCE |
			CobolPreprocessor_NOTERM |CobolPreprocessor_NOTERMINAL |CobolPreprocessor_NOTEST |
			CobolPreprocessor_NOTHREAD |CobolPreprocessor_NOTRIG |CobolPreprocessor_NOVBREF |
			CobolPreprocessor_NOWORD |CobolPreprocessor_NOX |CobolPreprocessor_NOXREF |
			CobolPreprocessor_NOZWB |CobolPreprocessor_NS |CobolPreprocessor_NSEQ |
			CobolPreprocessor_NSYMBOL |CobolPreprocessor_NUM |CobolPreprocessor_NUMBER |
			CobolPreprocessor_NUMPROC |CobolPreprocessor_OBJ |CobolPreprocessor_OBJECT |
			CobolPreprocessor_OF |CobolPreprocessor_OFF |CobolPreprocessor_OFFSET |
			CobolPreprocessor_ON |CobolPreprocessor_OP |CobolPreprocessor_OPMARGINS |
			CobolPreprocessor_OPSEQUENCE |CobolPreprocessor_OPT |CobolPreprocessor_OPTFILE |
			CobolPreprocessor_OPTIMIZE |CobolPreprocessor_OPTIONS |CobolPreprocessor_OUT |
			CobolPreprocessor_OUTDD |CobolPreprocessor_PFD |CobolPreprocessor_PPTDBG |
			CobolPreprocessor_PGMN |CobolPreprocessor_PGMNAME |CobolPreprocessor_PROCESS |
			CobolPreprocessor_PROLOG |CobolPreprocessor_QUOTE |CobolPreprocessor_RENT |
			CobolPreprocessor_REPLACING |CobolPreprocessor_RMODE |CobolPreprocessor_SEP |
			CobolPreprocessor_SEPARATE |CobolPreprocessor_SEQ |CobolPreprocessor_SEQUENCE |
			CobolPreprocessor_SHORT |CobolPreprocessor_SIZE |CobolPreprocessor_SOURCE |
			CobolPreprocessor_SP |CobolPreprocessor_SPACE |CobolPreprocessor_SPIE |
			CobolPreprocessor_SQL |CobolPreprocessor_SQLC |CobolPreprocessor_SQLCCSID |
			CobolPreprocessor_SS |CobolPreprocessor_SSR |CobolPreprocessor_SSRANGE |
			CobolPreprocessor_STD |CobolPreprocessor_SYSEIB |CobolPreprocessor_SZ |
			CobolPreprocessor_TERM |CobolPreprocessor_TERMINAL |CobolPreprocessor_TEST |
			CobolPreprocessor_THREAD |CobolPreprocessor_TITLE |CobolPreprocessor_TRIG |
			CobolPreprocessor_TRUNC |CobolPreprocessor_UE |CobolPreprocessor_UPPER |
			CobolPreprocessor_VBREF |CobolPreprocessor_WD |CobolPreprocessor_XMLPARSE |
			CobolPreprocessor_XMLSS |CobolPreprocessor_XOPTS |CobolPreprocessor_XREF |
			CobolPreprocessor_YEARWINDOW |CobolPreprocessor_YW |CobolPreprocessor_ZWB |
			CobolPreprocessor_C_CHAR |CobolPreprocessor_D_CHAR |CobolPreprocessor_E_CHAR |
			CobolPreprocessor_F_CHAR |CobolPreprocessor_H_CHAR |CobolPreprocessor_I_CHAR |
			CobolPreprocessor_M_CHAR |CobolPreprocessor_N_CHAR |CobolPreprocessor_Q_CHAR |
			CobolPreprocessor_S_CHAR |CobolPreprocessor_U_CHAR |CobolPreprocessor_W_CHAR |
			CobolPreprocessor_X_CHAR |CobolPreprocessor_COMMACHAR |CobolPreprocessor_IDENTIFIER 
				=> {
					//recog.base.enter_outer_alt(_localctx.clone(), 2)?;
					recog.base.enter_outer_alt(None, 2)?;
					{
					/*InvokeRule cobolWord*/
					recog.base.set_state(505);
					recog.cobolWord()?;

					}
				}

				_ => Err(ANTLRError::NoAltError(NoViableAltError::new(&mut recog.base)))?
			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule()?;

		Ok(_localctx)
	}
}
//------------------- replacingPhrase ----------------
pub type ReplacingPhraseContextAll<'input> = ReplacingPhraseContext<'input>;


pub type ReplacingPhraseContext<'input> = BaseParserRuleContext<'input,ReplacingPhraseContextExt<'input>>;

#[derive(Clone)]
pub struct ReplacingPhraseContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> CobolPreprocessorParserContext<'input> for ReplacingPhraseContext<'input>{}

impl<'input,'a> Listenable<dyn CobolPreprocessorListener<'input> + 'a> for ReplacingPhraseContext<'input>{
		fn enter(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.enter_every_rule(self)?;
			listener.enter_replacingPhrase(self);
			Ok(())
		}fn exit(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.exit_replacingPhrase(self);
			listener.exit_every_rule(self)?;
			Ok(())
		}
}

impl<'input> CustomRuleContext<'input> for ReplacingPhraseContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = CobolPreprocessorParserContextType;
	fn get_rule_index(&self) -> usize { RULE_replacingPhrase }
	//fn type_rule_index() -> usize where Self: Sized { RULE_replacingPhrase }
}
antlr4rust::tid!{ReplacingPhraseContextExt<'a>}

impl<'input> ReplacingPhraseContextExt<'input>{
	fn new(parent: Option<Rc<dyn CobolPreprocessorParserContext<'input> + 'input > >, invoking_state: i32) -> Rc<ReplacingPhraseContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,ReplacingPhraseContextExt{

				ph:PhantomData
			}),
		)
	}
}

pub trait ReplacingPhraseContextAttrs<'input>: CobolPreprocessorParserContext<'input> + BorrowMut<ReplacingPhraseContextExt<'input>>{

/// Retrieves first TerminalNode corresponding to token REPLACING
/// Returns `None` if there is no child corresponding to token REPLACING
fn REPLACING(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_REPLACING, 0)
}
fn replaceClause_all(&self) ->  Vec<Rc<ReplaceClauseContextAll<'input>>> where Self:Sized{
	self.children_of_type()
}
fn replaceClause(&self, i: usize) -> Option<Rc<ReplaceClauseContextAll<'input>>> where Self:Sized{
	self.child_of_type(i)
}
/// Retrieves all `TerminalNode`s corresponding to token NEWLINE in current rule
fn NEWLINE_all(&self) -> Vec<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>>  where Self:Sized{
	self.children_of_type()
}
/// Retrieves 'i's TerminalNode corresponding to token NEWLINE, starting from 0.
/// Returns `None` if number of children corresponding to token NEWLINE is less or equal than `i`.
fn NEWLINE(&self, i: usize) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NEWLINE, i)
}

}

impl<'input> ReplacingPhraseContextAttrs<'input> for ReplacingPhraseContext<'input>{}

impl<'input, I> CobolPreprocessorParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	pub fn replacingPhrase(&mut self,)
	-> Result<Rc<ReplacingPhraseContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = ReplacingPhraseContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 20, RULE_replacingPhrase);
        let mut _localctx: Rc<ReplacingPhraseContextAll> = _localctx;
		let mut _la: i32 = -1;
		let result: Result<(), ANTLRError> = (|| {

			let mut _alt: i32;
			//recog.base.enter_outer_alt(_localctx.clone(), 1)?;
			recog.base.enter_outer_alt(None, 1)?;
			{
			recog.base.set_state(508);
			recog.base.match_token(CobolPreprocessor_REPLACING,&mut recog.err_handler)?;

			recog.base.set_state(512);
			recog.err_handler.sync(&mut recog.base)?;
			_la = recog.base.input.la(1);
			while _la==CobolPreprocessor_NEWLINE {
				{
				{
				recog.base.set_state(509);
				recog.base.match_token(CobolPreprocessor_NEWLINE,&mut recog.err_handler)?;

				}
				}
				recog.base.set_state(514);
				recog.err_handler.sync(&mut recog.base)?;
				_la = recog.base.input.la(1);
			}
			/*InvokeRule replaceClause*/
			recog.base.set_state(515);
			recog.replaceClause()?;

			recog.base.set_state(524);
			recog.err_handler.sync(&mut recog.base)?;
			_alt = recog.interpreter.adaptive_predict(45,&mut recog.base)?;
			while { _alt!=2 && _alt!=INVALID_ALT } {
				if _alt==1 {
					{
					{
					recog.base.set_state(517); 
					recog.err_handler.sync(&mut recog.base)?;
					_la = recog.base.input.la(1);
					loop {
						{
						{
						recog.base.set_state(516);
						recog.base.match_token(CobolPreprocessor_NEWLINE,&mut recog.err_handler)?;

						}
						}
						recog.base.set_state(519); 
						recog.err_handler.sync(&mut recog.base)?;
						_la = recog.base.input.la(1);
						if !(_la==CobolPreprocessor_NEWLINE) {break}
					}
					/*InvokeRule replaceClause*/
					recog.base.set_state(521);
					recog.replaceClause()?;

					}
					} 
				}
				recog.base.set_state(526);
				recog.err_handler.sync(&mut recog.base)?;
				_alt = recog.interpreter.adaptive_predict(45,&mut recog.base)?;
			}
			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule()?;

		Ok(_localctx)
	}
}
//------------------- replaceArea ----------------
pub type ReplaceAreaContextAll<'input> = ReplaceAreaContext<'input>;


pub type ReplaceAreaContext<'input> = BaseParserRuleContext<'input,ReplaceAreaContextExt<'input>>;

#[derive(Clone)]
pub struct ReplaceAreaContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> CobolPreprocessorParserContext<'input> for ReplaceAreaContext<'input>{}

impl<'input,'a> Listenable<dyn CobolPreprocessorListener<'input> + 'a> for ReplaceAreaContext<'input>{
		fn enter(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.enter_every_rule(self)?;
			listener.enter_replaceArea(self);
			Ok(())
		}fn exit(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.exit_replaceArea(self);
			listener.exit_every_rule(self)?;
			Ok(())
		}
}

impl<'input> CustomRuleContext<'input> for ReplaceAreaContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = CobolPreprocessorParserContextType;
	fn get_rule_index(&self) -> usize { RULE_replaceArea }
	//fn type_rule_index() -> usize where Self: Sized { RULE_replaceArea }
}
antlr4rust::tid!{ReplaceAreaContextExt<'a>}

impl<'input> ReplaceAreaContextExt<'input>{
	fn new(parent: Option<Rc<dyn CobolPreprocessorParserContext<'input> + 'input > >, invoking_state: i32) -> Rc<ReplaceAreaContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,ReplaceAreaContextExt{

				ph:PhantomData
			}),
		)
	}
}

pub trait ReplaceAreaContextAttrs<'input>: CobolPreprocessorParserContext<'input> + BorrowMut<ReplaceAreaContextExt<'input>>{

fn replaceByStatement(&self) -> Option<Rc<ReplaceByStatementContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
fn copyStatement_all(&self) ->  Vec<Rc<CopyStatementContextAll<'input>>> where Self:Sized{
	self.children_of_type()
}
fn copyStatement(&self, i: usize) -> Option<Rc<CopyStatementContextAll<'input>>> where Self:Sized{
	self.child_of_type(i)
}
fn charData_all(&self) ->  Vec<Rc<CharDataContextAll<'input>>> where Self:Sized{
	self.children_of_type()
}
fn charData(&self, i: usize) -> Option<Rc<CharDataContextAll<'input>>> where Self:Sized{
	self.child_of_type(i)
}
fn replaceOffStatement(&self) -> Option<Rc<ReplaceOffStatementContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}

}

impl<'input> ReplaceAreaContextAttrs<'input> for ReplaceAreaContext<'input>{}

impl<'input, I> CobolPreprocessorParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	pub fn replaceArea(&mut self,)
	-> Result<Rc<ReplaceAreaContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = ReplaceAreaContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 22, RULE_replaceArea);
        let mut _localctx: Rc<ReplaceAreaContextAll> = _localctx;
		let result: Result<(), ANTLRError> = (|| {

			let mut _alt: i32;
			//recog.base.enter_outer_alt(_localctx.clone(), 1)?;
			recog.base.enter_outer_alt(None, 1)?;
			{
			/*InvokeRule replaceByStatement*/
			recog.base.set_state(527);
			recog.replaceByStatement()?;

			recog.base.set_state(532);
			recog.err_handler.sync(&mut recog.base)?;
			_alt = recog.interpreter.adaptive_predict(47,&mut recog.base)?;
			while { _alt!=2 && _alt!=INVALID_ALT } {
				if _alt==1 {
					{
					recog.base.set_state(530);
					recog.err_handler.sync(&mut recog.base)?;
					match recog.base.input.la(1) {
					CobolPreprocessor_COPY 
						=> {
							{
							/*InvokeRule copyStatement*/
							recog.base.set_state(528);
							recog.copyStatement()?;

							}
						}

					CobolPreprocessor_ADATA |CobolPreprocessor_ADV |CobolPreprocessor_ALIAS |
					CobolPreprocessor_ANSI |CobolPreprocessor_ANY |CobolPreprocessor_APOST |
					CobolPreprocessor_AR |CobolPreprocessor_ARITH |CobolPreprocessor_AUTO |
					CobolPreprocessor_AWO |CobolPreprocessor_BIN |CobolPreprocessor_BLOCK0 |
					CobolPreprocessor_BUF |CobolPreprocessor_BUFSIZE |CobolPreprocessor_BY |
					CobolPreprocessor_CBL |CobolPreprocessor_CBLCARD |CobolPreprocessor_CO |
					CobolPreprocessor_COBOL2 |CobolPreprocessor_COBOL3 |CobolPreprocessor_CODEPAGE |
					CobolPreprocessor_COMPAT |CobolPreprocessor_COMPILE |CobolPreprocessor_CP |
					CobolPreprocessor_CPP |CobolPreprocessor_CPSM |CobolPreprocessor_CS |
					CobolPreprocessor_CURR |CobolPreprocessor_CURRENCY |CobolPreprocessor_DATA |
					CobolPreprocessor_DATEPROC |CobolPreprocessor_DBCS |CobolPreprocessor_DD |
					CobolPreprocessor_DEBUG |CobolPreprocessor_DECK |CobolPreprocessor_DIAGTRUNC |
					CobolPreprocessor_DLI |CobolPreprocessor_DLL |CobolPreprocessor_DP |
					CobolPreprocessor_DTR |CobolPreprocessor_DU |CobolPreprocessor_DUMP |
					CobolPreprocessor_DYN |CobolPreprocessor_DYNAM |CobolPreprocessor_EDF |
					CobolPreprocessor_EJECT |CobolPreprocessor_EJPD |CobolPreprocessor_EN |
					CobolPreprocessor_ENGLISH |CobolPreprocessor_EPILOG |CobolPreprocessor_EXCI |
					CobolPreprocessor_EXIT |CobolPreprocessor_EXP |CobolPreprocessor_EXPORTALL |
					CobolPreprocessor_EXTEND |CobolPreprocessor_FASTSRT |CobolPreprocessor_FLAG |
					CobolPreprocessor_FLAGSTD |CobolPreprocessor_FSRT |CobolPreprocessor_FULL |
					CobolPreprocessor_GDS |CobolPreprocessor_GRAPHIC |CobolPreprocessor_HOOK |
					CobolPreprocessor_IN |CobolPreprocessor_INTDATE |CobolPreprocessor_JA |
					CobolPreprocessor_JP |CobolPreprocessor_KA |CobolPreprocessor_LANG |
					CobolPreprocessor_LANGUAGE |CobolPreprocessor_LC |CobolPreprocessor_LENGTH |
					CobolPreprocessor_LIB |CobolPreprocessor_LILIAN |CobolPreprocessor_LIN |
					CobolPreprocessor_LINECOUNT |CobolPreprocessor_LINKAGE |CobolPreprocessor_LIST |
					CobolPreprocessor_LM |CobolPreprocessor_LONGMIXED |CobolPreprocessor_LONGUPPER |
					CobolPreprocessor_LPARENCHAR |CobolPreprocessor_LU |CobolPreprocessor_MAP |
					CobolPreprocessor_MARGINS |CobolPreprocessor_MAX |CobolPreprocessor_MD |
					CobolPreprocessor_MDECK |CobolPreprocessor_MIG |CobolPreprocessor_MIXED |
					CobolPreprocessor_NAME |CobolPreprocessor_NAT |CobolPreprocessor_NATIONAL |
					CobolPreprocessor_NATLANG |CobolPreprocessor_NN |CobolPreprocessor_NO |
					CobolPreprocessor_NOADATA |CobolPreprocessor_NOADV |CobolPreprocessor_NOALIAS |
					CobolPreprocessor_NOAWO |CobolPreprocessor_NOBLOCK0 |CobolPreprocessor_NOC |
					CobolPreprocessor_NOCBLCARD |CobolPreprocessor_NOCICS |CobolPreprocessor_NOCMPR2 |
					CobolPreprocessor_NOCOMPILE |CobolPreprocessor_NOCPSM |CobolPreprocessor_NOCURR |
					CobolPreprocessor_NOCURRENCY |CobolPreprocessor_NOD |CobolPreprocessor_NODATEPROC |
					CobolPreprocessor_NODBCS |CobolPreprocessor_NODE |CobolPreprocessor_NODEBUG |
					CobolPreprocessor_NODECK |CobolPreprocessor_NODIAGTRUNC |CobolPreprocessor_NODLL |
					CobolPreprocessor_NODU |CobolPreprocessor_NODUMP |CobolPreprocessor_NODP |
					CobolPreprocessor_NODTR |CobolPreprocessor_NODYN |CobolPreprocessor_NODYNAM |
					CobolPreprocessor_NOEDF |CobolPreprocessor_NOEJPD |CobolPreprocessor_NOEPILOG |
					CobolPreprocessor_NOEXIT |CobolPreprocessor_NOEXP |CobolPreprocessor_NOEXPORTALL |
					CobolPreprocessor_NOF |CobolPreprocessor_NOFASTSRT |CobolPreprocessor_NOFEPI |
					CobolPreprocessor_NOFLAG |CobolPreprocessor_NOFLAGMIG |CobolPreprocessor_NOFLAGSTD |
					CobolPreprocessor_NOFSRT |CobolPreprocessor_NOGRAPHIC |CobolPreprocessor_NOHOOK |
					CobolPreprocessor_NOLENGTH |CobolPreprocessor_NOLIB |CobolPreprocessor_NOLINKAGE |
					CobolPreprocessor_NOLIST |CobolPreprocessor_NOMAP |CobolPreprocessor_NOMD |
					CobolPreprocessor_NOMDECK |CobolPreprocessor_NONAME |CobolPreprocessor_NONUM |
					CobolPreprocessor_NONUMBER |CobolPreprocessor_NOOBJ |CobolPreprocessor_NOOBJECT |
					CobolPreprocessor_NOOFF |CobolPreprocessor_NOOFFSET |CobolPreprocessor_NOOPSEQUENCE |
					CobolPreprocessor_NOOPT |CobolPreprocessor_NOOPTIMIZE |CobolPreprocessor_NOOPTIONS |
					CobolPreprocessor_NOP |CobolPreprocessor_NOPFD |CobolPreprocessor_NOPROLOG |
					CobolPreprocessor_NORENT |CobolPreprocessor_NOS |CobolPreprocessor_NOSEP |
					CobolPreprocessor_NOSEPARATE |CobolPreprocessor_NOSEQ |CobolPreprocessor_NOSOURCE |
					CobolPreprocessor_NOSPIE |CobolPreprocessor_NOSQL |CobolPreprocessor_NOSQLC |
					CobolPreprocessor_NOSQLCCSID |CobolPreprocessor_NOSSR |CobolPreprocessor_NOSSRANGE |
					CobolPreprocessor_NOSTDTRUNC |CobolPreprocessor_NOSEQUENCE |CobolPreprocessor_NOTERM |
					CobolPreprocessor_NOTERMINAL |CobolPreprocessor_NOTEST |CobolPreprocessor_NOTHREAD |
					CobolPreprocessor_NOTRIG |CobolPreprocessor_NOVBREF |CobolPreprocessor_NOWORD |
					CobolPreprocessor_NOX |CobolPreprocessor_NOXREF |CobolPreprocessor_NOZWB |
					CobolPreprocessor_NS |CobolPreprocessor_NSEQ |CobolPreprocessor_NSYMBOL |
					CobolPreprocessor_NUM |CobolPreprocessor_NUMBER |CobolPreprocessor_NUMPROC |
					CobolPreprocessor_OBJ |CobolPreprocessor_OBJECT |CobolPreprocessor_OF |
					CobolPreprocessor_OFF |CobolPreprocessor_OFFSET |CobolPreprocessor_ON |
					CobolPreprocessor_OP |CobolPreprocessor_OPMARGINS |CobolPreprocessor_OPSEQUENCE |
					CobolPreprocessor_OPT |CobolPreprocessor_OPTFILE |CobolPreprocessor_OPTIMIZE |
					CobolPreprocessor_OPTIONS |CobolPreprocessor_OUT |CobolPreprocessor_OUTDD |
					CobolPreprocessor_PFD |CobolPreprocessor_PPTDBG |CobolPreprocessor_PGMN |
					CobolPreprocessor_PGMNAME |CobolPreprocessor_PROCESS |CobolPreprocessor_PROLOG |
					CobolPreprocessor_QUOTE |CobolPreprocessor_RENT |CobolPreprocessor_REPLACING |
					CobolPreprocessor_RMODE |CobolPreprocessor_RPARENCHAR |CobolPreprocessor_SEP |
					CobolPreprocessor_SEPARATE |CobolPreprocessor_SEQ |CobolPreprocessor_SEQUENCE |
					CobolPreprocessor_SHORT |CobolPreprocessor_SIZE |CobolPreprocessor_SOURCE |
					CobolPreprocessor_SP |CobolPreprocessor_SPACE |CobolPreprocessor_SPIE |
					CobolPreprocessor_SQL |CobolPreprocessor_SQLC |CobolPreprocessor_SQLCCSID |
					CobolPreprocessor_SS |CobolPreprocessor_SSR |CobolPreprocessor_SSRANGE |
					CobolPreprocessor_STD |CobolPreprocessor_SYSEIB |CobolPreprocessor_SZ |
					CobolPreprocessor_TERM |CobolPreprocessor_TERMINAL |CobolPreprocessor_TEST |
					CobolPreprocessor_THREAD |CobolPreprocessor_TITLE |CobolPreprocessor_TRIG |
					CobolPreprocessor_TRUNC |CobolPreprocessor_UE |CobolPreprocessor_UPPER |
					CobolPreprocessor_VBREF |CobolPreprocessor_WD |CobolPreprocessor_XMLPARSE |
					CobolPreprocessor_XMLSS |CobolPreprocessor_XOPTS |CobolPreprocessor_XREF |
					CobolPreprocessor_YEARWINDOW |CobolPreprocessor_YW |CobolPreprocessor_ZWB |
					CobolPreprocessor_C_CHAR |CobolPreprocessor_D_CHAR |CobolPreprocessor_E_CHAR |
					CobolPreprocessor_F_CHAR |CobolPreprocessor_H_CHAR |CobolPreprocessor_I_CHAR |
					CobolPreprocessor_M_CHAR |CobolPreprocessor_N_CHAR |CobolPreprocessor_Q_CHAR |
					CobolPreprocessor_S_CHAR |CobolPreprocessor_U_CHAR |CobolPreprocessor_W_CHAR |
					CobolPreprocessor_X_CHAR |CobolPreprocessor_COMMACHAR |CobolPreprocessor_DOT |
					CobolPreprocessor_NONNUMERICLITERAL |CobolPreprocessor_NUMERICLITERAL |
					CobolPreprocessor_IDENTIFIER |CobolPreprocessor_FILENAME |CobolPreprocessor_NEWLINE |
					CobolPreprocessor_TEXT 
						=> {
							{
							/*InvokeRule charData*/
							recog.base.set_state(529);
							recog.charData()?;

							}
						}

						_ => Err(ANTLRError::NoAltError(NoViableAltError::new(&mut recog.base)))?
					}
					} 
				}
				recog.base.set_state(534);
				recog.err_handler.sync(&mut recog.base)?;
				_alt = recog.interpreter.adaptive_predict(47,&mut recog.base)?;
			}
			recog.base.set_state(536);
			recog.err_handler.sync(&mut recog.base)?;
			match  recog.interpreter.adaptive_predict(48,&mut recog.base)? {
				x if x == 1=>{
					{
					/*InvokeRule replaceOffStatement*/
					recog.base.set_state(535);
					recog.replaceOffStatement()?;

					}
				}

				_ => {}
			}
			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule()?;

		Ok(_localctx)
	}
}
//------------------- replaceByStatement ----------------
pub type ReplaceByStatementContextAll<'input> = ReplaceByStatementContext<'input>;


pub type ReplaceByStatementContext<'input> = BaseParserRuleContext<'input,ReplaceByStatementContextExt<'input>>;

#[derive(Clone)]
pub struct ReplaceByStatementContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> CobolPreprocessorParserContext<'input> for ReplaceByStatementContext<'input>{}

impl<'input,'a> Listenable<dyn CobolPreprocessorListener<'input> + 'a> for ReplaceByStatementContext<'input>{
		fn enter(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.enter_every_rule(self)?;
			listener.enter_replaceByStatement(self);
			Ok(())
		}fn exit(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.exit_replaceByStatement(self);
			listener.exit_every_rule(self)?;
			Ok(())
		}
}

impl<'input> CustomRuleContext<'input> for ReplaceByStatementContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = CobolPreprocessorParserContextType;
	fn get_rule_index(&self) -> usize { RULE_replaceByStatement }
	//fn type_rule_index() -> usize where Self: Sized { RULE_replaceByStatement }
}
antlr4rust::tid!{ReplaceByStatementContextExt<'a>}

impl<'input> ReplaceByStatementContextExt<'input>{
	fn new(parent: Option<Rc<dyn CobolPreprocessorParserContext<'input> + 'input > >, invoking_state: i32) -> Rc<ReplaceByStatementContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,ReplaceByStatementContextExt{

				ph:PhantomData
			}),
		)
	}
}

pub trait ReplaceByStatementContextAttrs<'input>: CobolPreprocessorParserContext<'input> + BorrowMut<ReplaceByStatementContextExt<'input>>{

/// Retrieves first TerminalNode corresponding to token REPLACE
/// Returns `None` if there is no child corresponding to token REPLACE
fn REPLACE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_REPLACE, 0)
}
/// Retrieves first TerminalNode corresponding to token DOT
/// Returns `None` if there is no child corresponding to token DOT
fn DOT(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_DOT, 0)
}
fn replaceClause_all(&self) ->  Vec<Rc<ReplaceClauseContextAll<'input>>> where Self:Sized{
	self.children_of_type()
}
fn replaceClause(&self, i: usize) -> Option<Rc<ReplaceClauseContextAll<'input>>> where Self:Sized{
	self.child_of_type(i)
}
/// Retrieves all `TerminalNode`s corresponding to token NEWLINE in current rule
fn NEWLINE_all(&self) -> Vec<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>>  where Self:Sized{
	self.children_of_type()
}
/// Retrieves 'i's TerminalNode corresponding to token NEWLINE, starting from 0.
/// Returns `None` if number of children corresponding to token NEWLINE is less or equal than `i`.
fn NEWLINE(&self, i: usize) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NEWLINE, i)
}

}

impl<'input> ReplaceByStatementContextAttrs<'input> for ReplaceByStatementContext<'input>{}

impl<'input, I> CobolPreprocessorParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	pub fn replaceByStatement(&mut self,)
	-> Result<Rc<ReplaceByStatementContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = ReplaceByStatementContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 24, RULE_replaceByStatement);
        let mut _localctx: Rc<ReplaceByStatementContextAll> = _localctx;
		let mut _la: i32 = -1;
		let result: Result<(), ANTLRError> = (|| {

			let mut _alt: i32;
			//recog.base.enter_outer_alt(_localctx.clone(), 1)?;
			recog.base.enter_outer_alt(None, 1)?;
			{
			recog.base.set_state(538);
			recog.base.match_token(CobolPreprocessor_REPLACE,&mut recog.err_handler)?;

			recog.base.set_state(546); 
			recog.err_handler.sync(&mut recog.base)?;
			_alt = 1;
			loop {
				match _alt {
				    x if x == 1=>
					{
					{
					recog.base.set_state(542);
					recog.err_handler.sync(&mut recog.base)?;
					_la = recog.base.input.la(1);
					while _la==CobolPreprocessor_NEWLINE {
						{
						{
						recog.base.set_state(539);
						recog.base.match_token(CobolPreprocessor_NEWLINE,&mut recog.err_handler)?;

						}
						}
						recog.base.set_state(544);
						recog.err_handler.sync(&mut recog.base)?;
						_la = recog.base.input.la(1);
					}
					/*InvokeRule replaceClause*/
					recog.base.set_state(545);
					recog.replaceClause()?;

					}
					}

				_ => Err(ANTLRError::NoAltError(NoViableAltError::new(&mut recog.base)))?
				}
				recog.base.set_state(548); 
				recog.err_handler.sync(&mut recog.base)?;
				_alt = recog.interpreter.adaptive_predict(50,&mut recog.base)?;
				if _alt==2 || _alt==INVALID_ALT { break }
			}
			recog.base.set_state(550);
			recog.base.match_token(CobolPreprocessor_DOT,&mut recog.err_handler)?;

			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule()?;

		Ok(_localctx)
	}
}
//------------------- replaceOffStatement ----------------
pub type ReplaceOffStatementContextAll<'input> = ReplaceOffStatementContext<'input>;


pub type ReplaceOffStatementContext<'input> = BaseParserRuleContext<'input,ReplaceOffStatementContextExt<'input>>;

#[derive(Clone)]
pub struct ReplaceOffStatementContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> CobolPreprocessorParserContext<'input> for ReplaceOffStatementContext<'input>{}

impl<'input,'a> Listenable<dyn CobolPreprocessorListener<'input> + 'a> for ReplaceOffStatementContext<'input>{
		fn enter(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.enter_every_rule(self)?;
			listener.enter_replaceOffStatement(self);
			Ok(())
		}fn exit(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.exit_replaceOffStatement(self);
			listener.exit_every_rule(self)?;
			Ok(())
		}
}

impl<'input> CustomRuleContext<'input> for ReplaceOffStatementContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = CobolPreprocessorParserContextType;
	fn get_rule_index(&self) -> usize { RULE_replaceOffStatement }
	//fn type_rule_index() -> usize where Self: Sized { RULE_replaceOffStatement }
}
antlr4rust::tid!{ReplaceOffStatementContextExt<'a>}

impl<'input> ReplaceOffStatementContextExt<'input>{
	fn new(parent: Option<Rc<dyn CobolPreprocessorParserContext<'input> + 'input > >, invoking_state: i32) -> Rc<ReplaceOffStatementContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,ReplaceOffStatementContextExt{

				ph:PhantomData
			}),
		)
	}
}

pub trait ReplaceOffStatementContextAttrs<'input>: CobolPreprocessorParserContext<'input> + BorrowMut<ReplaceOffStatementContextExt<'input>>{

/// Retrieves first TerminalNode corresponding to token REPLACE
/// Returns `None` if there is no child corresponding to token REPLACE
fn REPLACE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_REPLACE, 0)
}
/// Retrieves first TerminalNode corresponding to token OFF
/// Returns `None` if there is no child corresponding to token OFF
fn OFF(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_OFF, 0)
}
/// Retrieves first TerminalNode corresponding to token DOT
/// Returns `None` if there is no child corresponding to token DOT
fn DOT(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_DOT, 0)
}

}

impl<'input> ReplaceOffStatementContextAttrs<'input> for ReplaceOffStatementContext<'input>{}

impl<'input, I> CobolPreprocessorParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	pub fn replaceOffStatement(&mut self,)
	-> Result<Rc<ReplaceOffStatementContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = ReplaceOffStatementContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 26, RULE_replaceOffStatement);
        let mut _localctx: Rc<ReplaceOffStatementContextAll> = _localctx;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1)?;
			recog.base.enter_outer_alt(None, 1)?;
			{
			recog.base.set_state(552);
			recog.base.match_token(CobolPreprocessor_REPLACE,&mut recog.err_handler)?;

			recog.base.set_state(553);
			recog.base.match_token(CobolPreprocessor_OFF,&mut recog.err_handler)?;

			recog.base.set_state(554);
			recog.base.match_token(CobolPreprocessor_DOT,&mut recog.err_handler)?;

			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule()?;

		Ok(_localctx)
	}
}
//------------------- replaceClause ----------------
pub type ReplaceClauseContextAll<'input> = ReplaceClauseContext<'input>;


pub type ReplaceClauseContext<'input> = BaseParserRuleContext<'input,ReplaceClauseContextExt<'input>>;

#[derive(Clone)]
pub struct ReplaceClauseContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> CobolPreprocessorParserContext<'input> for ReplaceClauseContext<'input>{}

impl<'input,'a> Listenable<dyn CobolPreprocessorListener<'input> + 'a> for ReplaceClauseContext<'input>{
		fn enter(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.enter_every_rule(self)?;
			listener.enter_replaceClause(self);
			Ok(())
		}fn exit(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.exit_replaceClause(self);
			listener.exit_every_rule(self)?;
			Ok(())
		}
}

impl<'input> CustomRuleContext<'input> for ReplaceClauseContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = CobolPreprocessorParserContextType;
	fn get_rule_index(&self) -> usize { RULE_replaceClause }
	//fn type_rule_index() -> usize where Self: Sized { RULE_replaceClause }
}
antlr4rust::tid!{ReplaceClauseContextExt<'a>}

impl<'input> ReplaceClauseContextExt<'input>{
	fn new(parent: Option<Rc<dyn CobolPreprocessorParserContext<'input> + 'input > >, invoking_state: i32) -> Rc<ReplaceClauseContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,ReplaceClauseContextExt{

				ph:PhantomData
			}),
		)
	}
}

pub trait ReplaceClauseContextAttrs<'input>: CobolPreprocessorParserContext<'input> + BorrowMut<ReplaceClauseContextExt<'input>>{

fn replaceable(&self) -> Option<Rc<ReplaceableContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
/// Retrieves first TerminalNode corresponding to token BY
/// Returns `None` if there is no child corresponding to token BY
fn BY(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_BY, 0)
}
fn replacement(&self) -> Option<Rc<ReplacementContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
/// Retrieves all `TerminalNode`s corresponding to token NEWLINE in current rule
fn NEWLINE_all(&self) -> Vec<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>>  where Self:Sized{
	self.children_of_type()
}
/// Retrieves 'i's TerminalNode corresponding to token NEWLINE, starting from 0.
/// Returns `None` if number of children corresponding to token NEWLINE is less or equal than `i`.
fn NEWLINE(&self, i: usize) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NEWLINE, i)
}
fn directoryPhrase(&self) -> Option<Rc<DirectoryPhraseContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
fn familyPhrase(&self) -> Option<Rc<FamilyPhraseContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}

}

impl<'input> ReplaceClauseContextAttrs<'input> for ReplaceClauseContext<'input>{}

impl<'input, I> CobolPreprocessorParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	pub fn replaceClause(&mut self,)
	-> Result<Rc<ReplaceClauseContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = ReplaceClauseContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 28, RULE_replaceClause);
        let mut _localctx: Rc<ReplaceClauseContextAll> = _localctx;
		let mut _la: i32 = -1;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1)?;
			recog.base.enter_outer_alt(None, 1)?;
			{
			/*InvokeRule replaceable*/
			recog.base.set_state(556);
			recog.replaceable()?;

			recog.base.set_state(560);
			recog.err_handler.sync(&mut recog.base)?;
			_la = recog.base.input.la(1);
			while _la==CobolPreprocessor_NEWLINE {
				{
				{
				recog.base.set_state(557);
				recog.base.match_token(CobolPreprocessor_NEWLINE,&mut recog.err_handler)?;

				}
				}
				recog.base.set_state(562);
				recog.err_handler.sync(&mut recog.base)?;
				_la = recog.base.input.la(1);
			}
			recog.base.set_state(563);
			recog.base.match_token(CobolPreprocessor_BY,&mut recog.err_handler)?;

			recog.base.set_state(567);
			recog.err_handler.sync(&mut recog.base)?;
			_la = recog.base.input.la(1);
			while _la==CobolPreprocessor_NEWLINE {
				{
				{
				recog.base.set_state(564);
				recog.base.match_token(CobolPreprocessor_NEWLINE,&mut recog.err_handler)?;

				}
				}
				recog.base.set_state(569);
				recog.err_handler.sync(&mut recog.base)?;
				_la = recog.base.input.la(1);
			}
			/*InvokeRule replacement*/
			recog.base.set_state(570);
			recog.replacement()?;

			recog.base.set_state(578);
			recog.err_handler.sync(&mut recog.base)?;
			match  recog.interpreter.adaptive_predict(54,&mut recog.base)? {
				x if x == 1=>{
					{
					recog.base.set_state(574);
					recog.err_handler.sync(&mut recog.base)?;
					_la = recog.base.input.la(1);
					while _la==CobolPreprocessor_NEWLINE {
						{
						{
						recog.base.set_state(571);
						recog.base.match_token(CobolPreprocessor_NEWLINE,&mut recog.err_handler)?;

						}
						}
						recog.base.set_state(576);
						recog.err_handler.sync(&mut recog.base)?;
						_la = recog.base.input.la(1);
					}
					/*InvokeRule directoryPhrase*/
					recog.base.set_state(577);
					recog.directoryPhrase()?;

					}
				}

				_ => {}
			}
			recog.base.set_state(587);
			recog.err_handler.sync(&mut recog.base)?;
			match  recog.interpreter.adaptive_predict(56,&mut recog.base)? {
				x if x == 1=>{
					{
					recog.base.set_state(583);
					recog.err_handler.sync(&mut recog.base)?;
					_la = recog.base.input.la(1);
					while _la==CobolPreprocessor_NEWLINE {
						{
						{
						recog.base.set_state(580);
						recog.base.match_token(CobolPreprocessor_NEWLINE,&mut recog.err_handler)?;

						}
						}
						recog.base.set_state(585);
						recog.err_handler.sync(&mut recog.base)?;
						_la = recog.base.input.la(1);
					}
					/*InvokeRule familyPhrase*/
					recog.base.set_state(586);
					recog.familyPhrase()?;

					}
				}

				_ => {}
			}
			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule()?;

		Ok(_localctx)
	}
}
//------------------- directoryPhrase ----------------
pub type DirectoryPhraseContextAll<'input> = DirectoryPhraseContext<'input>;


pub type DirectoryPhraseContext<'input> = BaseParserRuleContext<'input,DirectoryPhraseContextExt<'input>>;

#[derive(Clone)]
pub struct DirectoryPhraseContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> CobolPreprocessorParserContext<'input> for DirectoryPhraseContext<'input>{}

impl<'input,'a> Listenable<dyn CobolPreprocessorListener<'input> + 'a> for DirectoryPhraseContext<'input>{
		fn enter(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.enter_every_rule(self)?;
			listener.enter_directoryPhrase(self);
			Ok(())
		}fn exit(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.exit_directoryPhrase(self);
			listener.exit_every_rule(self)?;
			Ok(())
		}
}

impl<'input> CustomRuleContext<'input> for DirectoryPhraseContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = CobolPreprocessorParserContextType;
	fn get_rule_index(&self) -> usize { RULE_directoryPhrase }
	//fn type_rule_index() -> usize where Self: Sized { RULE_directoryPhrase }
}
antlr4rust::tid!{DirectoryPhraseContextExt<'a>}

impl<'input> DirectoryPhraseContextExt<'input>{
	fn new(parent: Option<Rc<dyn CobolPreprocessorParserContext<'input> + 'input > >, invoking_state: i32) -> Rc<DirectoryPhraseContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,DirectoryPhraseContextExt{

				ph:PhantomData
			}),
		)
	}
}

pub trait DirectoryPhraseContextAttrs<'input>: CobolPreprocessorParserContext<'input> + BorrowMut<DirectoryPhraseContextExt<'input>>{

/// Retrieves first TerminalNode corresponding to token OF
/// Returns `None` if there is no child corresponding to token OF
fn OF(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_OF, 0)
}
/// Retrieves first TerminalNode corresponding to token IN
/// Returns `None` if there is no child corresponding to token IN
fn IN(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_IN, 0)
}
fn literal(&self) -> Option<Rc<LiteralContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
fn cobolWord(&self) -> Option<Rc<CobolWordContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
/// Retrieves all `TerminalNode`s corresponding to token NEWLINE in current rule
fn NEWLINE_all(&self) -> Vec<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>>  where Self:Sized{
	self.children_of_type()
}
/// Retrieves 'i's TerminalNode corresponding to token NEWLINE, starting from 0.
/// Returns `None` if number of children corresponding to token NEWLINE is less or equal than `i`.
fn NEWLINE(&self, i: usize) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NEWLINE, i)
}

}

impl<'input> DirectoryPhraseContextAttrs<'input> for DirectoryPhraseContext<'input>{}

impl<'input, I> CobolPreprocessorParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	pub fn directoryPhrase(&mut self,)
	-> Result<Rc<DirectoryPhraseContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = DirectoryPhraseContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 30, RULE_directoryPhrase);
        let mut _localctx: Rc<DirectoryPhraseContextAll> = _localctx;
		let mut _la: i32 = -1;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1)?;
			recog.base.enter_outer_alt(None, 1)?;
			{
			recog.base.set_state(589);
			_la = recog.base.input.la(1);
			if { !(_la==CobolPreprocessor_IN || _la==CobolPreprocessor_OF) } {
				recog.err_handler.recover_inline(&mut recog.base)?;

			}
			else {
				if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
				recog.err_handler.report_match(&mut recog.base);
				recog.base.consume(&mut recog.err_handler);
			}
			recog.base.set_state(593);
			recog.err_handler.sync(&mut recog.base)?;
			_la = recog.base.input.la(1);
			while _la==CobolPreprocessor_NEWLINE {
				{
				{
				recog.base.set_state(590);
				recog.base.match_token(CobolPreprocessor_NEWLINE,&mut recog.err_handler)?;

				}
				}
				recog.base.set_state(595);
				recog.err_handler.sync(&mut recog.base)?;
				_la = recog.base.input.la(1);
			}
			recog.base.set_state(598);
			recog.err_handler.sync(&mut recog.base)?;
			match recog.base.input.la(1) {
			CobolPreprocessor_NONNUMERICLITERAL |CobolPreprocessor_NUMERICLITERAL 
				=> {
					{
					/*InvokeRule literal*/
					recog.base.set_state(596);
					recog.literal()?;

					}
				}

			CobolPreprocessor_ADATA |CobolPreprocessor_ADV |CobolPreprocessor_ALIAS |
			CobolPreprocessor_ANSI |CobolPreprocessor_ANY |CobolPreprocessor_APOST |
			CobolPreprocessor_AR |CobolPreprocessor_ARITH |CobolPreprocessor_AUTO |
			CobolPreprocessor_AWO |CobolPreprocessor_BIN |CobolPreprocessor_BLOCK0 |
			CobolPreprocessor_BUF |CobolPreprocessor_BUFSIZE |CobolPreprocessor_BY |
			CobolPreprocessor_CBL |CobolPreprocessor_CBLCARD |CobolPreprocessor_CO |
			CobolPreprocessor_COBOL2 |CobolPreprocessor_COBOL3 |CobolPreprocessor_CODEPAGE |
			CobolPreprocessor_COMPAT |CobolPreprocessor_COMPILE |CobolPreprocessor_CP |
			CobolPreprocessor_CPP |CobolPreprocessor_CPSM |CobolPreprocessor_CS |
			CobolPreprocessor_CURR |CobolPreprocessor_CURRENCY |CobolPreprocessor_DATA |
			CobolPreprocessor_DATEPROC |CobolPreprocessor_DBCS |CobolPreprocessor_DD |
			CobolPreprocessor_DEBUG |CobolPreprocessor_DECK |CobolPreprocessor_DIAGTRUNC |
			CobolPreprocessor_DLI |CobolPreprocessor_DLL |CobolPreprocessor_DP |CobolPreprocessor_DTR |
			CobolPreprocessor_DU |CobolPreprocessor_DUMP |CobolPreprocessor_DYN |
			CobolPreprocessor_DYNAM |CobolPreprocessor_EDF |CobolPreprocessor_EJECT |
			CobolPreprocessor_EJPD |CobolPreprocessor_EN |CobolPreprocessor_ENGLISH |
			CobolPreprocessor_EPILOG |CobolPreprocessor_EXCI |CobolPreprocessor_EXIT |
			CobolPreprocessor_EXP |CobolPreprocessor_EXPORTALL |CobolPreprocessor_EXTEND |
			CobolPreprocessor_FASTSRT |CobolPreprocessor_FLAG |CobolPreprocessor_FLAGSTD |
			CobolPreprocessor_FSRT |CobolPreprocessor_FULL |CobolPreprocessor_GDS |
			CobolPreprocessor_GRAPHIC |CobolPreprocessor_HOOK |CobolPreprocessor_IN |
			CobolPreprocessor_INTDATE |CobolPreprocessor_JA |CobolPreprocessor_JP |
			CobolPreprocessor_KA |CobolPreprocessor_LANG |CobolPreprocessor_LANGUAGE |
			CobolPreprocessor_LC |CobolPreprocessor_LENGTH |CobolPreprocessor_LIB |
			CobolPreprocessor_LILIAN |CobolPreprocessor_LIN |CobolPreprocessor_LINECOUNT |
			CobolPreprocessor_LINKAGE |CobolPreprocessor_LIST |CobolPreprocessor_LM |
			CobolPreprocessor_LONGMIXED |CobolPreprocessor_LONGUPPER |CobolPreprocessor_LU |
			CobolPreprocessor_MAP |CobolPreprocessor_MARGINS |CobolPreprocessor_MAX |
			CobolPreprocessor_MD |CobolPreprocessor_MDECK |CobolPreprocessor_MIG |
			CobolPreprocessor_MIXED |CobolPreprocessor_NAME |CobolPreprocessor_NAT |
			CobolPreprocessor_NATIONAL |CobolPreprocessor_NATLANG |CobolPreprocessor_NN |
			CobolPreprocessor_NO |CobolPreprocessor_NOADATA |CobolPreprocessor_NOADV |
			CobolPreprocessor_NOALIAS |CobolPreprocessor_NOAWO |CobolPreprocessor_NOBLOCK0 |
			CobolPreprocessor_NOC |CobolPreprocessor_NOCBLCARD |CobolPreprocessor_NOCICS |
			CobolPreprocessor_NOCMPR2 |CobolPreprocessor_NOCOMPILE |CobolPreprocessor_NOCPSM |
			CobolPreprocessor_NOCURR |CobolPreprocessor_NOCURRENCY |CobolPreprocessor_NOD |
			CobolPreprocessor_NODATEPROC |CobolPreprocessor_NODBCS |CobolPreprocessor_NODE |
			CobolPreprocessor_NODEBUG |CobolPreprocessor_NODECK |CobolPreprocessor_NODIAGTRUNC |
			CobolPreprocessor_NODLL |CobolPreprocessor_NODU |CobolPreprocessor_NODUMP |
			CobolPreprocessor_NODP |CobolPreprocessor_NODTR |CobolPreprocessor_NODYN |
			CobolPreprocessor_NODYNAM |CobolPreprocessor_NOEDF |CobolPreprocessor_NOEJPD |
			CobolPreprocessor_NOEPILOG |CobolPreprocessor_NOEXIT |CobolPreprocessor_NOEXP |
			CobolPreprocessor_NOEXPORTALL |CobolPreprocessor_NOF |CobolPreprocessor_NOFASTSRT |
			CobolPreprocessor_NOFEPI |CobolPreprocessor_NOFLAG |CobolPreprocessor_NOFLAGMIG |
			CobolPreprocessor_NOFLAGSTD |CobolPreprocessor_NOFSRT |CobolPreprocessor_NOGRAPHIC |
			CobolPreprocessor_NOHOOK |CobolPreprocessor_NOLENGTH |CobolPreprocessor_NOLIB |
			CobolPreprocessor_NOLINKAGE |CobolPreprocessor_NOLIST |CobolPreprocessor_NOMAP |
			CobolPreprocessor_NOMD |CobolPreprocessor_NOMDECK |CobolPreprocessor_NONAME |
			CobolPreprocessor_NONUM |CobolPreprocessor_NONUMBER |CobolPreprocessor_NOOBJ |
			CobolPreprocessor_NOOBJECT |CobolPreprocessor_NOOFF |CobolPreprocessor_NOOFFSET |
			CobolPreprocessor_NOOPSEQUENCE |CobolPreprocessor_NOOPT |CobolPreprocessor_NOOPTIMIZE |
			CobolPreprocessor_NOOPTIONS |CobolPreprocessor_NOP |CobolPreprocessor_NOPFD |
			CobolPreprocessor_NOPROLOG |CobolPreprocessor_NORENT |CobolPreprocessor_NOS |
			CobolPreprocessor_NOSEP |CobolPreprocessor_NOSEPARATE |CobolPreprocessor_NOSEQ |
			CobolPreprocessor_NOSOURCE |CobolPreprocessor_NOSPIE |CobolPreprocessor_NOSQL |
			CobolPreprocessor_NOSQLC |CobolPreprocessor_NOSQLCCSID |CobolPreprocessor_NOSSR |
			CobolPreprocessor_NOSSRANGE |CobolPreprocessor_NOSTDTRUNC |CobolPreprocessor_NOSEQUENCE |
			CobolPreprocessor_NOTERM |CobolPreprocessor_NOTERMINAL |CobolPreprocessor_NOTEST |
			CobolPreprocessor_NOTHREAD |CobolPreprocessor_NOTRIG |CobolPreprocessor_NOVBREF |
			CobolPreprocessor_NOWORD |CobolPreprocessor_NOX |CobolPreprocessor_NOXREF |
			CobolPreprocessor_NOZWB |CobolPreprocessor_NS |CobolPreprocessor_NSEQ |
			CobolPreprocessor_NSYMBOL |CobolPreprocessor_NUM |CobolPreprocessor_NUMBER |
			CobolPreprocessor_NUMPROC |CobolPreprocessor_OBJ |CobolPreprocessor_OBJECT |
			CobolPreprocessor_OF |CobolPreprocessor_OFF |CobolPreprocessor_OFFSET |
			CobolPreprocessor_ON |CobolPreprocessor_OP |CobolPreprocessor_OPMARGINS |
			CobolPreprocessor_OPSEQUENCE |CobolPreprocessor_OPT |CobolPreprocessor_OPTFILE |
			CobolPreprocessor_OPTIMIZE |CobolPreprocessor_OPTIONS |CobolPreprocessor_OUT |
			CobolPreprocessor_OUTDD |CobolPreprocessor_PFD |CobolPreprocessor_PPTDBG |
			CobolPreprocessor_PGMN |CobolPreprocessor_PGMNAME |CobolPreprocessor_PROCESS |
			CobolPreprocessor_PROLOG |CobolPreprocessor_QUOTE |CobolPreprocessor_RENT |
			CobolPreprocessor_REPLACING |CobolPreprocessor_RMODE |CobolPreprocessor_SEP |
			CobolPreprocessor_SEPARATE |CobolPreprocessor_SEQ |CobolPreprocessor_SEQUENCE |
			CobolPreprocessor_SHORT |CobolPreprocessor_SIZE |CobolPreprocessor_SOURCE |
			CobolPreprocessor_SP |CobolPreprocessor_SPACE |CobolPreprocessor_SPIE |
			CobolPreprocessor_SQL |CobolPreprocessor_SQLC |CobolPreprocessor_SQLCCSID |
			CobolPreprocessor_SS |CobolPreprocessor_SSR |CobolPreprocessor_SSRANGE |
			CobolPreprocessor_STD |CobolPreprocessor_SYSEIB |CobolPreprocessor_SZ |
			CobolPreprocessor_TERM |CobolPreprocessor_TERMINAL |CobolPreprocessor_TEST |
			CobolPreprocessor_THREAD |CobolPreprocessor_TITLE |CobolPreprocessor_TRIG |
			CobolPreprocessor_TRUNC |CobolPreprocessor_UE |CobolPreprocessor_UPPER |
			CobolPreprocessor_VBREF |CobolPreprocessor_WD |CobolPreprocessor_XMLPARSE |
			CobolPreprocessor_XMLSS |CobolPreprocessor_XOPTS |CobolPreprocessor_XREF |
			CobolPreprocessor_YEARWINDOW |CobolPreprocessor_YW |CobolPreprocessor_ZWB |
			CobolPreprocessor_C_CHAR |CobolPreprocessor_D_CHAR |CobolPreprocessor_E_CHAR |
			CobolPreprocessor_F_CHAR |CobolPreprocessor_H_CHAR |CobolPreprocessor_I_CHAR |
			CobolPreprocessor_M_CHAR |CobolPreprocessor_N_CHAR |CobolPreprocessor_Q_CHAR |
			CobolPreprocessor_S_CHAR |CobolPreprocessor_U_CHAR |CobolPreprocessor_W_CHAR |
			CobolPreprocessor_X_CHAR |CobolPreprocessor_COMMACHAR |CobolPreprocessor_IDENTIFIER 
				=> {
					{
					/*InvokeRule cobolWord*/
					recog.base.set_state(597);
					recog.cobolWord()?;

					}
				}

				_ => Err(ANTLRError::NoAltError(NoViableAltError::new(&mut recog.base)))?
			}
			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule()?;

		Ok(_localctx)
	}
}
//------------------- familyPhrase ----------------
pub type FamilyPhraseContextAll<'input> = FamilyPhraseContext<'input>;


pub type FamilyPhraseContext<'input> = BaseParserRuleContext<'input,FamilyPhraseContextExt<'input>>;

#[derive(Clone)]
pub struct FamilyPhraseContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> CobolPreprocessorParserContext<'input> for FamilyPhraseContext<'input>{}

impl<'input,'a> Listenable<dyn CobolPreprocessorListener<'input> + 'a> for FamilyPhraseContext<'input>{
		fn enter(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.enter_every_rule(self)?;
			listener.enter_familyPhrase(self);
			Ok(())
		}fn exit(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.exit_familyPhrase(self);
			listener.exit_every_rule(self)?;
			Ok(())
		}
}

impl<'input> CustomRuleContext<'input> for FamilyPhraseContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = CobolPreprocessorParserContextType;
	fn get_rule_index(&self) -> usize { RULE_familyPhrase }
	//fn type_rule_index() -> usize where Self: Sized { RULE_familyPhrase }
}
antlr4rust::tid!{FamilyPhraseContextExt<'a>}

impl<'input> FamilyPhraseContextExt<'input>{
	fn new(parent: Option<Rc<dyn CobolPreprocessorParserContext<'input> + 'input > >, invoking_state: i32) -> Rc<FamilyPhraseContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,FamilyPhraseContextExt{

				ph:PhantomData
			}),
		)
	}
}

pub trait FamilyPhraseContextAttrs<'input>: CobolPreprocessorParserContext<'input> + BorrowMut<FamilyPhraseContextExt<'input>>{

/// Retrieves first TerminalNode corresponding to token ON
/// Returns `None` if there is no child corresponding to token ON
fn ON(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_ON, 0)
}
fn literal(&self) -> Option<Rc<LiteralContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
fn cobolWord(&self) -> Option<Rc<CobolWordContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
/// Retrieves all `TerminalNode`s corresponding to token NEWLINE in current rule
fn NEWLINE_all(&self) -> Vec<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>>  where Self:Sized{
	self.children_of_type()
}
/// Retrieves 'i's TerminalNode corresponding to token NEWLINE, starting from 0.
/// Returns `None` if number of children corresponding to token NEWLINE is less or equal than `i`.
fn NEWLINE(&self, i: usize) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NEWLINE, i)
}

}

impl<'input> FamilyPhraseContextAttrs<'input> for FamilyPhraseContext<'input>{}

impl<'input, I> CobolPreprocessorParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	pub fn familyPhrase(&mut self,)
	-> Result<Rc<FamilyPhraseContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = FamilyPhraseContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 32, RULE_familyPhrase);
        let mut _localctx: Rc<FamilyPhraseContextAll> = _localctx;
		let mut _la: i32 = -1;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1)?;
			recog.base.enter_outer_alt(None, 1)?;
			{
			recog.base.set_state(600);
			recog.base.match_token(CobolPreprocessor_ON,&mut recog.err_handler)?;

			recog.base.set_state(604);
			recog.err_handler.sync(&mut recog.base)?;
			_la = recog.base.input.la(1);
			while _la==CobolPreprocessor_NEWLINE {
				{
				{
				recog.base.set_state(601);
				recog.base.match_token(CobolPreprocessor_NEWLINE,&mut recog.err_handler)?;

				}
				}
				recog.base.set_state(606);
				recog.err_handler.sync(&mut recog.base)?;
				_la = recog.base.input.la(1);
			}
			recog.base.set_state(609);
			recog.err_handler.sync(&mut recog.base)?;
			match recog.base.input.la(1) {
			CobolPreprocessor_NONNUMERICLITERAL |CobolPreprocessor_NUMERICLITERAL 
				=> {
					{
					/*InvokeRule literal*/
					recog.base.set_state(607);
					recog.literal()?;

					}
				}

			CobolPreprocessor_ADATA |CobolPreprocessor_ADV |CobolPreprocessor_ALIAS |
			CobolPreprocessor_ANSI |CobolPreprocessor_ANY |CobolPreprocessor_APOST |
			CobolPreprocessor_AR |CobolPreprocessor_ARITH |CobolPreprocessor_AUTO |
			CobolPreprocessor_AWO |CobolPreprocessor_BIN |CobolPreprocessor_BLOCK0 |
			CobolPreprocessor_BUF |CobolPreprocessor_BUFSIZE |CobolPreprocessor_BY |
			CobolPreprocessor_CBL |CobolPreprocessor_CBLCARD |CobolPreprocessor_CO |
			CobolPreprocessor_COBOL2 |CobolPreprocessor_COBOL3 |CobolPreprocessor_CODEPAGE |
			CobolPreprocessor_COMPAT |CobolPreprocessor_COMPILE |CobolPreprocessor_CP |
			CobolPreprocessor_CPP |CobolPreprocessor_CPSM |CobolPreprocessor_CS |
			CobolPreprocessor_CURR |CobolPreprocessor_CURRENCY |CobolPreprocessor_DATA |
			CobolPreprocessor_DATEPROC |CobolPreprocessor_DBCS |CobolPreprocessor_DD |
			CobolPreprocessor_DEBUG |CobolPreprocessor_DECK |CobolPreprocessor_DIAGTRUNC |
			CobolPreprocessor_DLI |CobolPreprocessor_DLL |CobolPreprocessor_DP |CobolPreprocessor_DTR |
			CobolPreprocessor_DU |CobolPreprocessor_DUMP |CobolPreprocessor_DYN |
			CobolPreprocessor_DYNAM |CobolPreprocessor_EDF |CobolPreprocessor_EJECT |
			CobolPreprocessor_EJPD |CobolPreprocessor_EN |CobolPreprocessor_ENGLISH |
			CobolPreprocessor_EPILOG |CobolPreprocessor_EXCI |CobolPreprocessor_EXIT |
			CobolPreprocessor_EXP |CobolPreprocessor_EXPORTALL |CobolPreprocessor_EXTEND |
			CobolPreprocessor_FASTSRT |CobolPreprocessor_FLAG |CobolPreprocessor_FLAGSTD |
			CobolPreprocessor_FSRT |CobolPreprocessor_FULL |CobolPreprocessor_GDS |
			CobolPreprocessor_GRAPHIC |CobolPreprocessor_HOOK |CobolPreprocessor_IN |
			CobolPreprocessor_INTDATE |CobolPreprocessor_JA |CobolPreprocessor_JP |
			CobolPreprocessor_KA |CobolPreprocessor_LANG |CobolPreprocessor_LANGUAGE |
			CobolPreprocessor_LC |CobolPreprocessor_LENGTH |CobolPreprocessor_LIB |
			CobolPreprocessor_LILIAN |CobolPreprocessor_LIN |CobolPreprocessor_LINECOUNT |
			CobolPreprocessor_LINKAGE |CobolPreprocessor_LIST |CobolPreprocessor_LM |
			CobolPreprocessor_LONGMIXED |CobolPreprocessor_LONGUPPER |CobolPreprocessor_LU |
			CobolPreprocessor_MAP |CobolPreprocessor_MARGINS |CobolPreprocessor_MAX |
			CobolPreprocessor_MD |CobolPreprocessor_MDECK |CobolPreprocessor_MIG |
			CobolPreprocessor_MIXED |CobolPreprocessor_NAME |CobolPreprocessor_NAT |
			CobolPreprocessor_NATIONAL |CobolPreprocessor_NATLANG |CobolPreprocessor_NN |
			CobolPreprocessor_NO |CobolPreprocessor_NOADATA |CobolPreprocessor_NOADV |
			CobolPreprocessor_NOALIAS |CobolPreprocessor_NOAWO |CobolPreprocessor_NOBLOCK0 |
			CobolPreprocessor_NOC |CobolPreprocessor_NOCBLCARD |CobolPreprocessor_NOCICS |
			CobolPreprocessor_NOCMPR2 |CobolPreprocessor_NOCOMPILE |CobolPreprocessor_NOCPSM |
			CobolPreprocessor_NOCURR |CobolPreprocessor_NOCURRENCY |CobolPreprocessor_NOD |
			CobolPreprocessor_NODATEPROC |CobolPreprocessor_NODBCS |CobolPreprocessor_NODE |
			CobolPreprocessor_NODEBUG |CobolPreprocessor_NODECK |CobolPreprocessor_NODIAGTRUNC |
			CobolPreprocessor_NODLL |CobolPreprocessor_NODU |CobolPreprocessor_NODUMP |
			CobolPreprocessor_NODP |CobolPreprocessor_NODTR |CobolPreprocessor_NODYN |
			CobolPreprocessor_NODYNAM |CobolPreprocessor_NOEDF |CobolPreprocessor_NOEJPD |
			CobolPreprocessor_NOEPILOG |CobolPreprocessor_NOEXIT |CobolPreprocessor_NOEXP |
			CobolPreprocessor_NOEXPORTALL |CobolPreprocessor_NOF |CobolPreprocessor_NOFASTSRT |
			CobolPreprocessor_NOFEPI |CobolPreprocessor_NOFLAG |CobolPreprocessor_NOFLAGMIG |
			CobolPreprocessor_NOFLAGSTD |CobolPreprocessor_NOFSRT |CobolPreprocessor_NOGRAPHIC |
			CobolPreprocessor_NOHOOK |CobolPreprocessor_NOLENGTH |CobolPreprocessor_NOLIB |
			CobolPreprocessor_NOLINKAGE |CobolPreprocessor_NOLIST |CobolPreprocessor_NOMAP |
			CobolPreprocessor_NOMD |CobolPreprocessor_NOMDECK |CobolPreprocessor_NONAME |
			CobolPreprocessor_NONUM |CobolPreprocessor_NONUMBER |CobolPreprocessor_NOOBJ |
			CobolPreprocessor_NOOBJECT |CobolPreprocessor_NOOFF |CobolPreprocessor_NOOFFSET |
			CobolPreprocessor_NOOPSEQUENCE |CobolPreprocessor_NOOPT |CobolPreprocessor_NOOPTIMIZE |
			CobolPreprocessor_NOOPTIONS |CobolPreprocessor_NOP |CobolPreprocessor_NOPFD |
			CobolPreprocessor_NOPROLOG |CobolPreprocessor_NORENT |CobolPreprocessor_NOS |
			CobolPreprocessor_NOSEP |CobolPreprocessor_NOSEPARATE |CobolPreprocessor_NOSEQ |
			CobolPreprocessor_NOSOURCE |CobolPreprocessor_NOSPIE |CobolPreprocessor_NOSQL |
			CobolPreprocessor_NOSQLC |CobolPreprocessor_NOSQLCCSID |CobolPreprocessor_NOSSR |
			CobolPreprocessor_NOSSRANGE |CobolPreprocessor_NOSTDTRUNC |CobolPreprocessor_NOSEQUENCE |
			CobolPreprocessor_NOTERM |CobolPreprocessor_NOTERMINAL |CobolPreprocessor_NOTEST |
			CobolPreprocessor_NOTHREAD |CobolPreprocessor_NOTRIG |CobolPreprocessor_NOVBREF |
			CobolPreprocessor_NOWORD |CobolPreprocessor_NOX |CobolPreprocessor_NOXREF |
			CobolPreprocessor_NOZWB |CobolPreprocessor_NS |CobolPreprocessor_NSEQ |
			CobolPreprocessor_NSYMBOL |CobolPreprocessor_NUM |CobolPreprocessor_NUMBER |
			CobolPreprocessor_NUMPROC |CobolPreprocessor_OBJ |CobolPreprocessor_OBJECT |
			CobolPreprocessor_OF |CobolPreprocessor_OFF |CobolPreprocessor_OFFSET |
			CobolPreprocessor_ON |CobolPreprocessor_OP |CobolPreprocessor_OPMARGINS |
			CobolPreprocessor_OPSEQUENCE |CobolPreprocessor_OPT |CobolPreprocessor_OPTFILE |
			CobolPreprocessor_OPTIMIZE |CobolPreprocessor_OPTIONS |CobolPreprocessor_OUT |
			CobolPreprocessor_OUTDD |CobolPreprocessor_PFD |CobolPreprocessor_PPTDBG |
			CobolPreprocessor_PGMN |CobolPreprocessor_PGMNAME |CobolPreprocessor_PROCESS |
			CobolPreprocessor_PROLOG |CobolPreprocessor_QUOTE |CobolPreprocessor_RENT |
			CobolPreprocessor_REPLACING |CobolPreprocessor_RMODE |CobolPreprocessor_SEP |
			CobolPreprocessor_SEPARATE |CobolPreprocessor_SEQ |CobolPreprocessor_SEQUENCE |
			CobolPreprocessor_SHORT |CobolPreprocessor_SIZE |CobolPreprocessor_SOURCE |
			CobolPreprocessor_SP |CobolPreprocessor_SPACE |CobolPreprocessor_SPIE |
			CobolPreprocessor_SQL |CobolPreprocessor_SQLC |CobolPreprocessor_SQLCCSID |
			CobolPreprocessor_SS |CobolPreprocessor_SSR |CobolPreprocessor_SSRANGE |
			CobolPreprocessor_STD |CobolPreprocessor_SYSEIB |CobolPreprocessor_SZ |
			CobolPreprocessor_TERM |CobolPreprocessor_TERMINAL |CobolPreprocessor_TEST |
			CobolPreprocessor_THREAD |CobolPreprocessor_TITLE |CobolPreprocessor_TRIG |
			CobolPreprocessor_TRUNC |CobolPreprocessor_UE |CobolPreprocessor_UPPER |
			CobolPreprocessor_VBREF |CobolPreprocessor_WD |CobolPreprocessor_XMLPARSE |
			CobolPreprocessor_XMLSS |CobolPreprocessor_XOPTS |CobolPreprocessor_XREF |
			CobolPreprocessor_YEARWINDOW |CobolPreprocessor_YW |CobolPreprocessor_ZWB |
			CobolPreprocessor_C_CHAR |CobolPreprocessor_D_CHAR |CobolPreprocessor_E_CHAR |
			CobolPreprocessor_F_CHAR |CobolPreprocessor_H_CHAR |CobolPreprocessor_I_CHAR |
			CobolPreprocessor_M_CHAR |CobolPreprocessor_N_CHAR |CobolPreprocessor_Q_CHAR |
			CobolPreprocessor_S_CHAR |CobolPreprocessor_U_CHAR |CobolPreprocessor_W_CHAR |
			CobolPreprocessor_X_CHAR |CobolPreprocessor_COMMACHAR |CobolPreprocessor_IDENTIFIER 
				=> {
					{
					/*InvokeRule cobolWord*/
					recog.base.set_state(608);
					recog.cobolWord()?;

					}
				}

				_ => Err(ANTLRError::NoAltError(NoViableAltError::new(&mut recog.base)))?
			}
			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule()?;

		Ok(_localctx)
	}
}
//------------------- replaceable ----------------
pub type ReplaceableContextAll<'input> = ReplaceableContext<'input>;


pub type ReplaceableContext<'input> = BaseParserRuleContext<'input,ReplaceableContextExt<'input>>;

#[derive(Clone)]
pub struct ReplaceableContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> CobolPreprocessorParserContext<'input> for ReplaceableContext<'input>{}

impl<'input,'a> Listenable<dyn CobolPreprocessorListener<'input> + 'a> for ReplaceableContext<'input>{
		fn enter(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.enter_every_rule(self)?;
			listener.enter_replaceable(self);
			Ok(())
		}fn exit(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.exit_replaceable(self);
			listener.exit_every_rule(self)?;
			Ok(())
		}
}

impl<'input> CustomRuleContext<'input> for ReplaceableContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = CobolPreprocessorParserContextType;
	fn get_rule_index(&self) -> usize { RULE_replaceable }
	//fn type_rule_index() -> usize where Self: Sized { RULE_replaceable }
}
antlr4rust::tid!{ReplaceableContextExt<'a>}

impl<'input> ReplaceableContextExt<'input>{
	fn new(parent: Option<Rc<dyn CobolPreprocessorParserContext<'input> + 'input > >, invoking_state: i32) -> Rc<ReplaceableContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,ReplaceableContextExt{

				ph:PhantomData
			}),
		)
	}
}

pub trait ReplaceableContextAttrs<'input>: CobolPreprocessorParserContext<'input> + BorrowMut<ReplaceableContextExt<'input>>{

fn literal(&self) -> Option<Rc<LiteralContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
fn cobolWord(&self) -> Option<Rc<CobolWordContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
fn pseudoText(&self) -> Option<Rc<PseudoTextContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
fn charDataLine(&self) -> Option<Rc<CharDataLineContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}

}

impl<'input> ReplaceableContextAttrs<'input> for ReplaceableContext<'input>{}

impl<'input, I> CobolPreprocessorParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	pub fn replaceable(&mut self,)
	-> Result<Rc<ReplaceableContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = ReplaceableContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 34, RULE_replaceable);
        let mut _localctx: Rc<ReplaceableContextAll> = _localctx;
		let result: Result<(), ANTLRError> = (|| {

			recog.base.set_state(615);
			recog.err_handler.sync(&mut recog.base)?;
			match  recog.interpreter.adaptive_predict(61,&mut recog.base)? {
				1 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 1)?;
					recog.base.enter_outer_alt(None, 1)?;
					{
					/*InvokeRule literal*/
					recog.base.set_state(611);
					recog.literal()?;

					}
				}
			,
				2 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 2)?;
					recog.base.enter_outer_alt(None, 2)?;
					{
					/*InvokeRule cobolWord*/
					recog.base.set_state(612);
					recog.cobolWord()?;

					}
				}
			,
				3 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 3)?;
					recog.base.enter_outer_alt(None, 3)?;
					{
					/*InvokeRule pseudoText*/
					recog.base.set_state(613);
					recog.pseudoText()?;

					}
				}
			,
				4 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 4)?;
					recog.base.enter_outer_alt(None, 4)?;
					{
					/*InvokeRule charDataLine*/
					recog.base.set_state(614);
					recog.charDataLine()?;

					}
				}

				_ => {}
			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule()?;

		Ok(_localctx)
	}
}
//------------------- replacement ----------------
pub type ReplacementContextAll<'input> = ReplacementContext<'input>;


pub type ReplacementContext<'input> = BaseParserRuleContext<'input,ReplacementContextExt<'input>>;

#[derive(Clone)]
pub struct ReplacementContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> CobolPreprocessorParserContext<'input> for ReplacementContext<'input>{}

impl<'input,'a> Listenable<dyn CobolPreprocessorListener<'input> + 'a> for ReplacementContext<'input>{
		fn enter(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.enter_every_rule(self)?;
			listener.enter_replacement(self);
			Ok(())
		}fn exit(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.exit_replacement(self);
			listener.exit_every_rule(self)?;
			Ok(())
		}
}

impl<'input> CustomRuleContext<'input> for ReplacementContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = CobolPreprocessorParserContextType;
	fn get_rule_index(&self) -> usize { RULE_replacement }
	//fn type_rule_index() -> usize where Self: Sized { RULE_replacement }
}
antlr4rust::tid!{ReplacementContextExt<'a>}

impl<'input> ReplacementContextExt<'input>{
	fn new(parent: Option<Rc<dyn CobolPreprocessorParserContext<'input> + 'input > >, invoking_state: i32) -> Rc<ReplacementContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,ReplacementContextExt{

				ph:PhantomData
			}),
		)
	}
}

pub trait ReplacementContextAttrs<'input>: CobolPreprocessorParserContext<'input> + BorrowMut<ReplacementContextExt<'input>>{

fn literal(&self) -> Option<Rc<LiteralContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
fn cobolWord(&self) -> Option<Rc<CobolWordContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
fn pseudoText(&self) -> Option<Rc<PseudoTextContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
fn charDataLine(&self) -> Option<Rc<CharDataLineContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}

}

impl<'input> ReplacementContextAttrs<'input> for ReplacementContext<'input>{}

impl<'input, I> CobolPreprocessorParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	pub fn replacement(&mut self,)
	-> Result<Rc<ReplacementContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = ReplacementContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 36, RULE_replacement);
        let mut _localctx: Rc<ReplacementContextAll> = _localctx;
		let result: Result<(), ANTLRError> = (|| {

			recog.base.set_state(621);
			recog.err_handler.sync(&mut recog.base)?;
			match  recog.interpreter.adaptive_predict(62,&mut recog.base)? {
				1 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 1)?;
					recog.base.enter_outer_alt(None, 1)?;
					{
					/*InvokeRule literal*/
					recog.base.set_state(617);
					recog.literal()?;

					}
				}
			,
				2 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 2)?;
					recog.base.enter_outer_alt(None, 2)?;
					{
					/*InvokeRule cobolWord*/
					recog.base.set_state(618);
					recog.cobolWord()?;

					}
				}
			,
				3 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 3)?;
					recog.base.enter_outer_alt(None, 3)?;
					{
					/*InvokeRule pseudoText*/
					recog.base.set_state(619);
					recog.pseudoText()?;

					}
				}
			,
				4 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 4)?;
					recog.base.enter_outer_alt(None, 4)?;
					{
					/*InvokeRule charDataLine*/
					recog.base.set_state(620);
					recog.charDataLine()?;

					}
				}

				_ => {}
			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule()?;

		Ok(_localctx)
	}
}
//------------------- ejectStatement ----------------
pub type EjectStatementContextAll<'input> = EjectStatementContext<'input>;


pub type EjectStatementContext<'input> = BaseParserRuleContext<'input,EjectStatementContextExt<'input>>;

#[derive(Clone)]
pub struct EjectStatementContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> CobolPreprocessorParserContext<'input> for EjectStatementContext<'input>{}

impl<'input,'a> Listenable<dyn CobolPreprocessorListener<'input> + 'a> for EjectStatementContext<'input>{
		fn enter(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.enter_every_rule(self)?;
			listener.enter_ejectStatement(self);
			Ok(())
		}fn exit(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.exit_ejectStatement(self);
			listener.exit_every_rule(self)?;
			Ok(())
		}
}

impl<'input> CustomRuleContext<'input> for EjectStatementContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = CobolPreprocessorParserContextType;
	fn get_rule_index(&self) -> usize { RULE_ejectStatement }
	//fn type_rule_index() -> usize where Self: Sized { RULE_ejectStatement }
}
antlr4rust::tid!{EjectStatementContextExt<'a>}

impl<'input> EjectStatementContextExt<'input>{
	fn new(parent: Option<Rc<dyn CobolPreprocessorParserContext<'input> + 'input > >, invoking_state: i32) -> Rc<EjectStatementContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,EjectStatementContextExt{

				ph:PhantomData
			}),
		)
	}
}

pub trait EjectStatementContextAttrs<'input>: CobolPreprocessorParserContext<'input> + BorrowMut<EjectStatementContextExt<'input>>{

/// Retrieves first TerminalNode corresponding to token EJECT
/// Returns `None` if there is no child corresponding to token EJECT
fn EJECT(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_EJECT, 0)
}
/// Retrieves first TerminalNode corresponding to token DOT
/// Returns `None` if there is no child corresponding to token DOT
fn DOT(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_DOT, 0)
}

}

impl<'input> EjectStatementContextAttrs<'input> for EjectStatementContext<'input>{}

impl<'input, I> CobolPreprocessorParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	pub fn ejectStatement(&mut self,)
	-> Result<Rc<EjectStatementContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = EjectStatementContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 38, RULE_ejectStatement);
        let mut _localctx: Rc<EjectStatementContextAll> = _localctx;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1)?;
			recog.base.enter_outer_alt(None, 1)?;
			{
			recog.base.set_state(623);
			recog.base.match_token(CobolPreprocessor_EJECT,&mut recog.err_handler)?;

			recog.base.set_state(625);
			recog.err_handler.sync(&mut recog.base)?;
			match  recog.interpreter.adaptive_predict(63,&mut recog.base)? {
				x if x == 1=>{
					{
					recog.base.set_state(624);
					recog.base.match_token(CobolPreprocessor_DOT,&mut recog.err_handler)?;

					}
				}

				_ => {}
			}
			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule()?;

		Ok(_localctx)
	}
}
//------------------- skipStatement ----------------
pub type SkipStatementContextAll<'input> = SkipStatementContext<'input>;


pub type SkipStatementContext<'input> = BaseParserRuleContext<'input,SkipStatementContextExt<'input>>;

#[derive(Clone)]
pub struct SkipStatementContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> CobolPreprocessorParserContext<'input> for SkipStatementContext<'input>{}

impl<'input,'a> Listenable<dyn CobolPreprocessorListener<'input> + 'a> for SkipStatementContext<'input>{
		fn enter(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.enter_every_rule(self)?;
			listener.enter_skipStatement(self);
			Ok(())
		}fn exit(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.exit_skipStatement(self);
			listener.exit_every_rule(self)?;
			Ok(())
		}
}

impl<'input> CustomRuleContext<'input> for SkipStatementContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = CobolPreprocessorParserContextType;
	fn get_rule_index(&self) -> usize { RULE_skipStatement }
	//fn type_rule_index() -> usize where Self: Sized { RULE_skipStatement }
}
antlr4rust::tid!{SkipStatementContextExt<'a>}

impl<'input> SkipStatementContextExt<'input>{
	fn new(parent: Option<Rc<dyn CobolPreprocessorParserContext<'input> + 'input > >, invoking_state: i32) -> Rc<SkipStatementContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,SkipStatementContextExt{

				ph:PhantomData
			}),
		)
	}
}

pub trait SkipStatementContextAttrs<'input>: CobolPreprocessorParserContext<'input> + BorrowMut<SkipStatementContextExt<'input>>{

/// Retrieves first TerminalNode corresponding to token SKIP1
/// Returns `None` if there is no child corresponding to token SKIP1
fn SKIP1(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_SKIP1, 0)
}
/// Retrieves first TerminalNode corresponding to token SKIP2
/// Returns `None` if there is no child corresponding to token SKIP2
fn SKIP2(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_SKIP2, 0)
}
/// Retrieves first TerminalNode corresponding to token SKIP3
/// Returns `None` if there is no child corresponding to token SKIP3
fn SKIP3(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_SKIP3, 0)
}
/// Retrieves first TerminalNode corresponding to token DOT
/// Returns `None` if there is no child corresponding to token DOT
fn DOT(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_DOT, 0)
}

}

impl<'input> SkipStatementContextAttrs<'input> for SkipStatementContext<'input>{}

impl<'input, I> CobolPreprocessorParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	pub fn skipStatement(&mut self,)
	-> Result<Rc<SkipStatementContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = SkipStatementContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 40, RULE_skipStatement);
        let mut _localctx: Rc<SkipStatementContextAll> = _localctx;
		let mut _la: i32 = -1;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1)?;
			recog.base.enter_outer_alt(None, 1)?;
			{
			recog.base.set_state(627);
			_la = recog.base.input.la(1);
			if { !(((((_la - 238)) & !0x3f) == 0 && ((1usize << (_la - 238)) & 7) != 0)) } {
				recog.err_handler.recover_inline(&mut recog.base)?;

			}
			else {
				if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
				recog.err_handler.report_match(&mut recog.base);
				recog.base.consume(&mut recog.err_handler);
			}
			recog.base.set_state(629);
			recog.err_handler.sync(&mut recog.base)?;
			match  recog.interpreter.adaptive_predict(64,&mut recog.base)? {
				x if x == 1=>{
					{
					recog.base.set_state(628);
					recog.base.match_token(CobolPreprocessor_DOT,&mut recog.err_handler)?;

					}
				}

				_ => {}
			}
			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule()?;

		Ok(_localctx)
	}
}
//------------------- titleStatement ----------------
pub type TitleStatementContextAll<'input> = TitleStatementContext<'input>;


pub type TitleStatementContext<'input> = BaseParserRuleContext<'input,TitleStatementContextExt<'input>>;

#[derive(Clone)]
pub struct TitleStatementContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> CobolPreprocessorParserContext<'input> for TitleStatementContext<'input>{}

impl<'input,'a> Listenable<dyn CobolPreprocessorListener<'input> + 'a> for TitleStatementContext<'input>{
		fn enter(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.enter_every_rule(self)?;
			listener.enter_titleStatement(self);
			Ok(())
		}fn exit(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.exit_titleStatement(self);
			listener.exit_every_rule(self)?;
			Ok(())
		}
}

impl<'input> CustomRuleContext<'input> for TitleStatementContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = CobolPreprocessorParserContextType;
	fn get_rule_index(&self) -> usize { RULE_titleStatement }
	//fn type_rule_index() -> usize where Self: Sized { RULE_titleStatement }
}
antlr4rust::tid!{TitleStatementContextExt<'a>}

impl<'input> TitleStatementContextExt<'input>{
	fn new(parent: Option<Rc<dyn CobolPreprocessorParserContext<'input> + 'input > >, invoking_state: i32) -> Rc<TitleStatementContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,TitleStatementContextExt{

				ph:PhantomData
			}),
		)
	}
}

pub trait TitleStatementContextAttrs<'input>: CobolPreprocessorParserContext<'input> + BorrowMut<TitleStatementContextExt<'input>>{

/// Retrieves first TerminalNode corresponding to token TITLE
/// Returns `None` if there is no child corresponding to token TITLE
fn TITLE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_TITLE, 0)
}
fn literal(&self) -> Option<Rc<LiteralContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
/// Retrieves first TerminalNode corresponding to token DOT
/// Returns `None` if there is no child corresponding to token DOT
fn DOT(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_DOT, 0)
}

}

impl<'input> TitleStatementContextAttrs<'input> for TitleStatementContext<'input>{}

impl<'input, I> CobolPreprocessorParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	pub fn titleStatement(&mut self,)
	-> Result<Rc<TitleStatementContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = TitleStatementContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 42, RULE_titleStatement);
        let mut _localctx: Rc<TitleStatementContextAll> = _localctx;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1)?;
			recog.base.enter_outer_alt(None, 1)?;
			{
			recog.base.set_state(631);
			recog.base.match_token(CobolPreprocessor_TITLE,&mut recog.err_handler)?;

			/*InvokeRule literal*/
			recog.base.set_state(632);
			recog.literal()?;

			recog.base.set_state(634);
			recog.err_handler.sync(&mut recog.base)?;
			match  recog.interpreter.adaptive_predict(65,&mut recog.base)? {
				x if x == 1=>{
					{
					recog.base.set_state(633);
					recog.base.match_token(CobolPreprocessor_DOT,&mut recog.err_handler)?;

					}
				}

				_ => {}
			}
			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule()?;

		Ok(_localctx)
	}
}
//------------------- pseudoText ----------------
pub type PseudoTextContextAll<'input> = PseudoTextContext<'input>;


pub type PseudoTextContext<'input> = BaseParserRuleContext<'input,PseudoTextContextExt<'input>>;

#[derive(Clone)]
pub struct PseudoTextContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> CobolPreprocessorParserContext<'input> for PseudoTextContext<'input>{}

impl<'input,'a> Listenable<dyn CobolPreprocessorListener<'input> + 'a> for PseudoTextContext<'input>{
		fn enter(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.enter_every_rule(self)?;
			listener.enter_pseudoText(self);
			Ok(())
		}fn exit(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.exit_pseudoText(self);
			listener.exit_every_rule(self)?;
			Ok(())
		}
}

impl<'input> CustomRuleContext<'input> for PseudoTextContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = CobolPreprocessorParserContextType;
	fn get_rule_index(&self) -> usize { RULE_pseudoText }
	//fn type_rule_index() -> usize where Self: Sized { RULE_pseudoText }
}
antlr4rust::tid!{PseudoTextContextExt<'a>}

impl<'input> PseudoTextContextExt<'input>{
	fn new(parent: Option<Rc<dyn CobolPreprocessorParserContext<'input> + 'input > >, invoking_state: i32) -> Rc<PseudoTextContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,PseudoTextContextExt{

				ph:PhantomData
			}),
		)
	}
}

pub trait PseudoTextContextAttrs<'input>: CobolPreprocessorParserContext<'input> + BorrowMut<PseudoTextContextExt<'input>>{

/// Retrieves all `TerminalNode`s corresponding to token DOUBLEEQUALCHAR in current rule
fn DOUBLEEQUALCHAR_all(&self) -> Vec<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>>  where Self:Sized{
	self.children_of_type()
}
/// Retrieves 'i's TerminalNode corresponding to token DOUBLEEQUALCHAR, starting from 0.
/// Returns `None` if number of children corresponding to token DOUBLEEQUALCHAR is less or equal than `i`.
fn DOUBLEEQUALCHAR(&self, i: usize) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_DOUBLEEQUALCHAR, i)
}
fn charData(&self) -> Option<Rc<CharDataContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}

}

impl<'input> PseudoTextContextAttrs<'input> for PseudoTextContext<'input>{}

impl<'input, I> CobolPreprocessorParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	pub fn pseudoText(&mut self,)
	-> Result<Rc<PseudoTextContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = PseudoTextContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 44, RULE_pseudoText);
        let mut _localctx: Rc<PseudoTextContextAll> = _localctx;
		let mut _la: i32 = -1;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1)?;
			recog.base.enter_outer_alt(None, 1)?;
			{
			recog.base.set_state(636);
			recog.base.match_token(CobolPreprocessor_DOUBLEEQUALCHAR,&mut recog.err_handler)?;

			recog.base.set_state(638);
			recog.err_handler.sync(&mut recog.base)?;
			_la = recog.base.input.la(1);
			if (((_la) & !0x3f) == 0 && ((1usize << _la) & 4261150718) != 0) || ((((_la - 32)) & !0x3f) == 0 && ((1usize << (_la - 32)) & 3748659199) != 0) || ((((_la - 64)) & !0x3f) == 0 && ((1usize << (_la - 64)) & 4294959103) != 0) || ((((_la - 96)) & !0x3f) == 0 && ((1usize << (_la - 96)) & 4294967295) != 0) || ((((_la - 128)) & !0x3f) == 0 && ((1usize << (_la - 128)) & 4294967295) != 0) || ((((_la - 160)) & !0x3f) == 0 && ((1usize << (_la - 160)) & 4227858431) != 0) || ((((_la - 192)) & !0x3f) == 0 && ((1usize << (_la - 192)) & 4026531839) != 0) || ((((_la - 224)) & !0x3f) == 0 && ((1usize << (_la - 224)) & 4292747263) != 0) || ((((_la - 256)) & !0x3f) == 0 && ((1usize << (_la - 256)) & 3992977271) != 0) || ((((_la - 288)) & !0x3f) == 0 && ((1usize << (_la - 288)) & 19) != 0) {
				{
				/*InvokeRule charData*/
				recog.base.set_state(637);
				recog.charData()?;

				}
			}

			recog.base.set_state(640);
			recog.base.match_token(CobolPreprocessor_DOUBLEEQUALCHAR,&mut recog.err_handler)?;

			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule()?;

		Ok(_localctx)
	}
}
//------------------- charData ----------------
pub type CharDataContextAll<'input> = CharDataContext<'input>;


pub type CharDataContext<'input> = BaseParserRuleContext<'input,CharDataContextExt<'input>>;

#[derive(Clone)]
pub struct CharDataContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> CobolPreprocessorParserContext<'input> for CharDataContext<'input>{}

impl<'input,'a> Listenable<dyn CobolPreprocessorListener<'input> + 'a> for CharDataContext<'input>{
		fn enter(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.enter_every_rule(self)?;
			listener.enter_charData(self);
			Ok(())
		}fn exit(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.exit_charData(self);
			listener.exit_every_rule(self)?;
			Ok(())
		}
}

impl<'input> CustomRuleContext<'input> for CharDataContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = CobolPreprocessorParserContextType;
	fn get_rule_index(&self) -> usize { RULE_charData }
	//fn type_rule_index() -> usize where Self: Sized { RULE_charData }
}
antlr4rust::tid!{CharDataContextExt<'a>}

impl<'input> CharDataContextExt<'input>{
	fn new(parent: Option<Rc<dyn CobolPreprocessorParserContext<'input> + 'input > >, invoking_state: i32) -> Rc<CharDataContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,CharDataContextExt{

				ph:PhantomData
			}),
		)
	}
}

pub trait CharDataContextAttrs<'input>: CobolPreprocessorParserContext<'input> + BorrowMut<CharDataContextExt<'input>>{

fn charDataLine_all(&self) ->  Vec<Rc<CharDataLineContextAll<'input>>> where Self:Sized{
	self.children_of_type()
}
fn charDataLine(&self, i: usize) -> Option<Rc<CharDataLineContextAll<'input>>> where Self:Sized{
	self.child_of_type(i)
}
/// Retrieves all `TerminalNode`s corresponding to token NEWLINE in current rule
fn NEWLINE_all(&self) -> Vec<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>>  where Self:Sized{
	self.children_of_type()
}
/// Retrieves 'i's TerminalNode corresponding to token NEWLINE, starting from 0.
/// Returns `None` if number of children corresponding to token NEWLINE is less or equal than `i`.
fn NEWLINE(&self, i: usize) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NEWLINE, i)
}

}

impl<'input> CharDataContextAttrs<'input> for CharDataContext<'input>{}

impl<'input, I> CobolPreprocessorParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	pub fn charData(&mut self,)
	-> Result<Rc<CharDataContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = CharDataContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 46, RULE_charData);
        let mut _localctx: Rc<CharDataContextAll> = _localctx;
		let result: Result<(), ANTLRError> = (|| {

			let mut _alt: i32;
			//recog.base.enter_outer_alt(_localctx.clone(), 1)?;
			recog.base.enter_outer_alt(None, 1)?;
			{
			recog.base.set_state(644); 
			recog.err_handler.sync(&mut recog.base)?;
			_alt = 1;
			loop {
				match _alt {
				    x if x == 1=>
					{
					recog.base.set_state(644);
					recog.err_handler.sync(&mut recog.base)?;
					match recog.base.input.la(1) {
					CobolPreprocessor_ADATA |CobolPreprocessor_ADV |CobolPreprocessor_ALIAS |
					CobolPreprocessor_ANSI |CobolPreprocessor_ANY |CobolPreprocessor_APOST |
					CobolPreprocessor_AR |CobolPreprocessor_ARITH |CobolPreprocessor_AUTO |
					CobolPreprocessor_AWO |CobolPreprocessor_BIN |CobolPreprocessor_BLOCK0 |
					CobolPreprocessor_BUF |CobolPreprocessor_BUFSIZE |CobolPreprocessor_BY |
					CobolPreprocessor_CBL |CobolPreprocessor_CBLCARD |CobolPreprocessor_CO |
					CobolPreprocessor_COBOL2 |CobolPreprocessor_COBOL3 |CobolPreprocessor_CODEPAGE |
					CobolPreprocessor_COMPAT |CobolPreprocessor_COMPILE |CobolPreprocessor_CP |
					CobolPreprocessor_CPP |CobolPreprocessor_CPSM |CobolPreprocessor_CS |
					CobolPreprocessor_CURR |CobolPreprocessor_CURRENCY |CobolPreprocessor_DATA |
					CobolPreprocessor_DATEPROC |CobolPreprocessor_DBCS |CobolPreprocessor_DD |
					CobolPreprocessor_DEBUG |CobolPreprocessor_DECK |CobolPreprocessor_DIAGTRUNC |
					CobolPreprocessor_DLI |CobolPreprocessor_DLL |CobolPreprocessor_DP |
					CobolPreprocessor_DTR |CobolPreprocessor_DU |CobolPreprocessor_DUMP |
					CobolPreprocessor_DYN |CobolPreprocessor_DYNAM |CobolPreprocessor_EDF |
					CobolPreprocessor_EJECT |CobolPreprocessor_EJPD |CobolPreprocessor_EN |
					CobolPreprocessor_ENGLISH |CobolPreprocessor_EPILOG |CobolPreprocessor_EXCI |
					CobolPreprocessor_EXIT |CobolPreprocessor_EXP |CobolPreprocessor_EXPORTALL |
					CobolPreprocessor_EXTEND |CobolPreprocessor_FASTSRT |CobolPreprocessor_FLAG |
					CobolPreprocessor_FLAGSTD |CobolPreprocessor_FSRT |CobolPreprocessor_FULL |
					CobolPreprocessor_GDS |CobolPreprocessor_GRAPHIC |CobolPreprocessor_HOOK |
					CobolPreprocessor_IN |CobolPreprocessor_INTDATE |CobolPreprocessor_JA |
					CobolPreprocessor_JP |CobolPreprocessor_KA |CobolPreprocessor_LANG |
					CobolPreprocessor_LANGUAGE |CobolPreprocessor_LC |CobolPreprocessor_LENGTH |
					CobolPreprocessor_LIB |CobolPreprocessor_LILIAN |CobolPreprocessor_LIN |
					CobolPreprocessor_LINECOUNT |CobolPreprocessor_LINKAGE |CobolPreprocessor_LIST |
					CobolPreprocessor_LM |CobolPreprocessor_LONGMIXED |CobolPreprocessor_LONGUPPER |
					CobolPreprocessor_LPARENCHAR |CobolPreprocessor_LU |CobolPreprocessor_MAP |
					CobolPreprocessor_MARGINS |CobolPreprocessor_MAX |CobolPreprocessor_MD |
					CobolPreprocessor_MDECK |CobolPreprocessor_MIG |CobolPreprocessor_MIXED |
					CobolPreprocessor_NAME |CobolPreprocessor_NAT |CobolPreprocessor_NATIONAL |
					CobolPreprocessor_NATLANG |CobolPreprocessor_NN |CobolPreprocessor_NO |
					CobolPreprocessor_NOADATA |CobolPreprocessor_NOADV |CobolPreprocessor_NOALIAS |
					CobolPreprocessor_NOAWO |CobolPreprocessor_NOBLOCK0 |CobolPreprocessor_NOC |
					CobolPreprocessor_NOCBLCARD |CobolPreprocessor_NOCICS |CobolPreprocessor_NOCMPR2 |
					CobolPreprocessor_NOCOMPILE |CobolPreprocessor_NOCPSM |CobolPreprocessor_NOCURR |
					CobolPreprocessor_NOCURRENCY |CobolPreprocessor_NOD |CobolPreprocessor_NODATEPROC |
					CobolPreprocessor_NODBCS |CobolPreprocessor_NODE |CobolPreprocessor_NODEBUG |
					CobolPreprocessor_NODECK |CobolPreprocessor_NODIAGTRUNC |CobolPreprocessor_NODLL |
					CobolPreprocessor_NODU |CobolPreprocessor_NODUMP |CobolPreprocessor_NODP |
					CobolPreprocessor_NODTR |CobolPreprocessor_NODYN |CobolPreprocessor_NODYNAM |
					CobolPreprocessor_NOEDF |CobolPreprocessor_NOEJPD |CobolPreprocessor_NOEPILOG |
					CobolPreprocessor_NOEXIT |CobolPreprocessor_NOEXP |CobolPreprocessor_NOEXPORTALL |
					CobolPreprocessor_NOF |CobolPreprocessor_NOFASTSRT |CobolPreprocessor_NOFEPI |
					CobolPreprocessor_NOFLAG |CobolPreprocessor_NOFLAGMIG |CobolPreprocessor_NOFLAGSTD |
					CobolPreprocessor_NOFSRT |CobolPreprocessor_NOGRAPHIC |CobolPreprocessor_NOHOOK |
					CobolPreprocessor_NOLENGTH |CobolPreprocessor_NOLIB |CobolPreprocessor_NOLINKAGE |
					CobolPreprocessor_NOLIST |CobolPreprocessor_NOMAP |CobolPreprocessor_NOMD |
					CobolPreprocessor_NOMDECK |CobolPreprocessor_NONAME |CobolPreprocessor_NONUM |
					CobolPreprocessor_NONUMBER |CobolPreprocessor_NOOBJ |CobolPreprocessor_NOOBJECT |
					CobolPreprocessor_NOOFF |CobolPreprocessor_NOOFFSET |CobolPreprocessor_NOOPSEQUENCE |
					CobolPreprocessor_NOOPT |CobolPreprocessor_NOOPTIMIZE |CobolPreprocessor_NOOPTIONS |
					CobolPreprocessor_NOP |CobolPreprocessor_NOPFD |CobolPreprocessor_NOPROLOG |
					CobolPreprocessor_NORENT |CobolPreprocessor_NOS |CobolPreprocessor_NOSEP |
					CobolPreprocessor_NOSEPARATE |CobolPreprocessor_NOSEQ |CobolPreprocessor_NOSOURCE |
					CobolPreprocessor_NOSPIE |CobolPreprocessor_NOSQL |CobolPreprocessor_NOSQLC |
					CobolPreprocessor_NOSQLCCSID |CobolPreprocessor_NOSSR |CobolPreprocessor_NOSSRANGE |
					CobolPreprocessor_NOSTDTRUNC |CobolPreprocessor_NOSEQUENCE |CobolPreprocessor_NOTERM |
					CobolPreprocessor_NOTERMINAL |CobolPreprocessor_NOTEST |CobolPreprocessor_NOTHREAD |
					CobolPreprocessor_NOTRIG |CobolPreprocessor_NOVBREF |CobolPreprocessor_NOWORD |
					CobolPreprocessor_NOX |CobolPreprocessor_NOXREF |CobolPreprocessor_NOZWB |
					CobolPreprocessor_NS |CobolPreprocessor_NSEQ |CobolPreprocessor_NSYMBOL |
					CobolPreprocessor_NUM |CobolPreprocessor_NUMBER |CobolPreprocessor_NUMPROC |
					CobolPreprocessor_OBJ |CobolPreprocessor_OBJECT |CobolPreprocessor_OF |
					CobolPreprocessor_OFF |CobolPreprocessor_OFFSET |CobolPreprocessor_ON |
					CobolPreprocessor_OP |CobolPreprocessor_OPMARGINS |CobolPreprocessor_OPSEQUENCE |
					CobolPreprocessor_OPT |CobolPreprocessor_OPTFILE |CobolPreprocessor_OPTIMIZE |
					CobolPreprocessor_OPTIONS |CobolPreprocessor_OUT |CobolPreprocessor_OUTDD |
					CobolPreprocessor_PFD |CobolPreprocessor_PPTDBG |CobolPreprocessor_PGMN |
					CobolPreprocessor_PGMNAME |CobolPreprocessor_PROCESS |CobolPreprocessor_PROLOG |
					CobolPreprocessor_QUOTE |CobolPreprocessor_RENT |CobolPreprocessor_REPLACING |
					CobolPreprocessor_RMODE |CobolPreprocessor_RPARENCHAR |CobolPreprocessor_SEP |
					CobolPreprocessor_SEPARATE |CobolPreprocessor_SEQ |CobolPreprocessor_SEQUENCE |
					CobolPreprocessor_SHORT |CobolPreprocessor_SIZE |CobolPreprocessor_SOURCE |
					CobolPreprocessor_SP |CobolPreprocessor_SPACE |CobolPreprocessor_SPIE |
					CobolPreprocessor_SQL |CobolPreprocessor_SQLC |CobolPreprocessor_SQLCCSID |
					CobolPreprocessor_SS |CobolPreprocessor_SSR |CobolPreprocessor_SSRANGE |
					CobolPreprocessor_STD |CobolPreprocessor_SYSEIB |CobolPreprocessor_SZ |
					CobolPreprocessor_TERM |CobolPreprocessor_TERMINAL |CobolPreprocessor_TEST |
					CobolPreprocessor_THREAD |CobolPreprocessor_TITLE |CobolPreprocessor_TRIG |
					CobolPreprocessor_TRUNC |CobolPreprocessor_UE |CobolPreprocessor_UPPER |
					CobolPreprocessor_VBREF |CobolPreprocessor_WD |CobolPreprocessor_XMLPARSE |
					CobolPreprocessor_XMLSS |CobolPreprocessor_XOPTS |CobolPreprocessor_XREF |
					CobolPreprocessor_YEARWINDOW |CobolPreprocessor_YW |CobolPreprocessor_ZWB |
					CobolPreprocessor_C_CHAR |CobolPreprocessor_D_CHAR |CobolPreprocessor_E_CHAR |
					CobolPreprocessor_F_CHAR |CobolPreprocessor_H_CHAR |CobolPreprocessor_I_CHAR |
					CobolPreprocessor_M_CHAR |CobolPreprocessor_N_CHAR |CobolPreprocessor_Q_CHAR |
					CobolPreprocessor_S_CHAR |CobolPreprocessor_U_CHAR |CobolPreprocessor_W_CHAR |
					CobolPreprocessor_X_CHAR |CobolPreprocessor_COMMACHAR |CobolPreprocessor_DOT |
					CobolPreprocessor_NONNUMERICLITERAL |CobolPreprocessor_NUMERICLITERAL |
					CobolPreprocessor_IDENTIFIER |CobolPreprocessor_FILENAME |CobolPreprocessor_TEXT 
						=> {
							{
							/*InvokeRule charDataLine*/
							recog.base.set_state(642);
							recog.charDataLine()?;

							}
						}

					CobolPreprocessor_NEWLINE 
						=> {
							{
							recog.base.set_state(643);
							recog.base.match_token(CobolPreprocessor_NEWLINE,&mut recog.err_handler)?;

							}
						}

						_ => Err(ANTLRError::NoAltError(NoViableAltError::new(&mut recog.base)))?
					}
					}

				_ => Err(ANTLRError::NoAltError(NoViableAltError::new(&mut recog.base)))?
				}
				recog.base.set_state(646); 
				recog.err_handler.sync(&mut recog.base)?;
				_alt = recog.interpreter.adaptive_predict(68,&mut recog.base)?;
				if _alt==2 || _alt==INVALID_ALT { break }
			}
			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule()?;

		Ok(_localctx)
	}
}
//------------------- charDataSql ----------------
pub type CharDataSqlContextAll<'input> = CharDataSqlContext<'input>;


pub type CharDataSqlContext<'input> = BaseParserRuleContext<'input,CharDataSqlContextExt<'input>>;

#[derive(Clone)]
pub struct CharDataSqlContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> CobolPreprocessorParserContext<'input> for CharDataSqlContext<'input>{}

impl<'input,'a> Listenable<dyn CobolPreprocessorListener<'input> + 'a> for CharDataSqlContext<'input>{
		fn enter(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.enter_every_rule(self)?;
			listener.enter_charDataSql(self);
			Ok(())
		}fn exit(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.exit_charDataSql(self);
			listener.exit_every_rule(self)?;
			Ok(())
		}
}

impl<'input> CustomRuleContext<'input> for CharDataSqlContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = CobolPreprocessorParserContextType;
	fn get_rule_index(&self) -> usize { RULE_charDataSql }
	//fn type_rule_index() -> usize where Self: Sized { RULE_charDataSql }
}
antlr4rust::tid!{CharDataSqlContextExt<'a>}

impl<'input> CharDataSqlContextExt<'input>{
	fn new(parent: Option<Rc<dyn CobolPreprocessorParserContext<'input> + 'input > >, invoking_state: i32) -> Rc<CharDataSqlContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,CharDataSqlContextExt{

				ph:PhantomData
			}),
		)
	}
}

pub trait CharDataSqlContextAttrs<'input>: CobolPreprocessorParserContext<'input> + BorrowMut<CharDataSqlContextExt<'input>>{

fn charDataLine_all(&self) ->  Vec<Rc<CharDataLineContextAll<'input>>> where Self:Sized{
	self.children_of_type()
}
fn charDataLine(&self, i: usize) -> Option<Rc<CharDataLineContextAll<'input>>> where Self:Sized{
	self.child_of_type(i)
}
/// Retrieves all `TerminalNode`s corresponding to token COPY in current rule
fn COPY_all(&self) -> Vec<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>>  where Self:Sized{
	self.children_of_type()
}
/// Retrieves 'i's TerminalNode corresponding to token COPY, starting from 0.
/// Returns `None` if number of children corresponding to token COPY is less or equal than `i`.
fn COPY(&self, i: usize) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_COPY, i)
}
/// Retrieves all `TerminalNode`s corresponding to token REPLACE in current rule
fn REPLACE_all(&self) -> Vec<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>>  where Self:Sized{
	self.children_of_type()
}
/// Retrieves 'i's TerminalNode corresponding to token REPLACE, starting from 0.
/// Returns `None` if number of children corresponding to token REPLACE is less or equal than `i`.
fn REPLACE(&self, i: usize) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_REPLACE, i)
}
/// Retrieves all `TerminalNode`s corresponding to token NEWLINE in current rule
fn NEWLINE_all(&self) -> Vec<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>>  where Self:Sized{
	self.children_of_type()
}
/// Retrieves 'i's TerminalNode corresponding to token NEWLINE, starting from 0.
/// Returns `None` if number of children corresponding to token NEWLINE is less or equal than `i`.
fn NEWLINE(&self, i: usize) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NEWLINE, i)
}

}

impl<'input> CharDataSqlContextAttrs<'input> for CharDataSqlContext<'input>{}

impl<'input, I> CobolPreprocessorParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	pub fn charDataSql(&mut self,)
	-> Result<Rc<CharDataSqlContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = CharDataSqlContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 48, RULE_charDataSql);
        let mut _localctx: Rc<CharDataSqlContextAll> = _localctx;
		let mut _la: i32 = -1;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1)?;
			recog.base.enter_outer_alt(None, 1)?;
			{
			recog.base.set_state(652); 
			recog.err_handler.sync(&mut recog.base)?;
			_la = recog.base.input.la(1);
			loop {
				{
				recog.base.set_state(652);
				recog.err_handler.sync(&mut recog.base)?;
				match recog.base.input.la(1) {
				CobolPreprocessor_ADATA |CobolPreprocessor_ADV |CobolPreprocessor_ALIAS |
				CobolPreprocessor_ANSI |CobolPreprocessor_ANY |CobolPreprocessor_APOST |
				CobolPreprocessor_AR |CobolPreprocessor_ARITH |CobolPreprocessor_AUTO |
				CobolPreprocessor_AWO |CobolPreprocessor_BIN |CobolPreprocessor_BLOCK0 |
				CobolPreprocessor_BUF |CobolPreprocessor_BUFSIZE |CobolPreprocessor_BY |
				CobolPreprocessor_CBL |CobolPreprocessor_CBLCARD |CobolPreprocessor_CO |
				CobolPreprocessor_COBOL2 |CobolPreprocessor_COBOL3 |CobolPreprocessor_CODEPAGE |
				CobolPreprocessor_COMPAT |CobolPreprocessor_COMPILE |CobolPreprocessor_CP |
				CobolPreprocessor_CPP |CobolPreprocessor_CPSM |CobolPreprocessor_CS |
				CobolPreprocessor_CURR |CobolPreprocessor_CURRENCY |CobolPreprocessor_DATA |
				CobolPreprocessor_DATEPROC |CobolPreprocessor_DBCS |CobolPreprocessor_DD |
				CobolPreprocessor_DEBUG |CobolPreprocessor_DECK |CobolPreprocessor_DIAGTRUNC |
				CobolPreprocessor_DLI |CobolPreprocessor_DLL |CobolPreprocessor_DP |
				CobolPreprocessor_DTR |CobolPreprocessor_DU |CobolPreprocessor_DUMP |
				CobolPreprocessor_DYN |CobolPreprocessor_DYNAM |CobolPreprocessor_EDF |
				CobolPreprocessor_EJECT |CobolPreprocessor_EJPD |CobolPreprocessor_EN |
				CobolPreprocessor_ENGLISH |CobolPreprocessor_EPILOG |CobolPreprocessor_EXCI |
				CobolPreprocessor_EXIT |CobolPreprocessor_EXP |CobolPreprocessor_EXPORTALL |
				CobolPreprocessor_EXTEND |CobolPreprocessor_FASTSRT |CobolPreprocessor_FLAG |
				CobolPreprocessor_FLAGSTD |CobolPreprocessor_FSRT |CobolPreprocessor_FULL |
				CobolPreprocessor_GDS |CobolPreprocessor_GRAPHIC |CobolPreprocessor_HOOK |
				CobolPreprocessor_IN |CobolPreprocessor_INTDATE |CobolPreprocessor_JA |
				CobolPreprocessor_JP |CobolPreprocessor_KA |CobolPreprocessor_LANG |
				CobolPreprocessor_LANGUAGE |CobolPreprocessor_LC |CobolPreprocessor_LENGTH |
				CobolPreprocessor_LIB |CobolPreprocessor_LILIAN |CobolPreprocessor_LIN |
				CobolPreprocessor_LINECOUNT |CobolPreprocessor_LINKAGE |CobolPreprocessor_LIST |
				CobolPreprocessor_LM |CobolPreprocessor_LONGMIXED |CobolPreprocessor_LONGUPPER |
				CobolPreprocessor_LPARENCHAR |CobolPreprocessor_LU |CobolPreprocessor_MAP |
				CobolPreprocessor_MARGINS |CobolPreprocessor_MAX |CobolPreprocessor_MD |
				CobolPreprocessor_MDECK |CobolPreprocessor_MIG |CobolPreprocessor_MIXED |
				CobolPreprocessor_NAME |CobolPreprocessor_NAT |CobolPreprocessor_NATIONAL |
				CobolPreprocessor_NATLANG |CobolPreprocessor_NN |CobolPreprocessor_NO |
				CobolPreprocessor_NOADATA |CobolPreprocessor_NOADV |CobolPreprocessor_NOALIAS |
				CobolPreprocessor_NOAWO |CobolPreprocessor_NOBLOCK0 |CobolPreprocessor_NOC |
				CobolPreprocessor_NOCBLCARD |CobolPreprocessor_NOCICS |CobolPreprocessor_NOCMPR2 |
				CobolPreprocessor_NOCOMPILE |CobolPreprocessor_NOCPSM |CobolPreprocessor_NOCURR |
				CobolPreprocessor_NOCURRENCY |CobolPreprocessor_NOD |CobolPreprocessor_NODATEPROC |
				CobolPreprocessor_NODBCS |CobolPreprocessor_NODE |CobolPreprocessor_NODEBUG |
				CobolPreprocessor_NODECK |CobolPreprocessor_NODIAGTRUNC |CobolPreprocessor_NODLL |
				CobolPreprocessor_NODU |CobolPreprocessor_NODUMP |CobolPreprocessor_NODP |
				CobolPreprocessor_NODTR |CobolPreprocessor_NODYN |CobolPreprocessor_NODYNAM |
				CobolPreprocessor_NOEDF |CobolPreprocessor_NOEJPD |CobolPreprocessor_NOEPILOG |
				CobolPreprocessor_NOEXIT |CobolPreprocessor_NOEXP |CobolPreprocessor_NOEXPORTALL |
				CobolPreprocessor_NOF |CobolPreprocessor_NOFASTSRT |CobolPreprocessor_NOFEPI |
				CobolPreprocessor_NOFLAG |CobolPreprocessor_NOFLAGMIG |CobolPreprocessor_NOFLAGSTD |
				CobolPreprocessor_NOFSRT |CobolPreprocessor_NOGRAPHIC |CobolPreprocessor_NOHOOK |
				CobolPreprocessor_NOLENGTH |CobolPreprocessor_NOLIB |CobolPreprocessor_NOLINKAGE |
				CobolPreprocessor_NOLIST |CobolPreprocessor_NOMAP |CobolPreprocessor_NOMD |
				CobolPreprocessor_NOMDECK |CobolPreprocessor_NONAME |CobolPreprocessor_NONUM |
				CobolPreprocessor_NONUMBER |CobolPreprocessor_NOOBJ |CobolPreprocessor_NOOBJECT |
				CobolPreprocessor_NOOFF |CobolPreprocessor_NOOFFSET |CobolPreprocessor_NOOPSEQUENCE |
				CobolPreprocessor_NOOPT |CobolPreprocessor_NOOPTIMIZE |CobolPreprocessor_NOOPTIONS |
				CobolPreprocessor_NOP |CobolPreprocessor_NOPFD |CobolPreprocessor_NOPROLOG |
				CobolPreprocessor_NORENT |CobolPreprocessor_NOS |CobolPreprocessor_NOSEP |
				CobolPreprocessor_NOSEPARATE |CobolPreprocessor_NOSEQ |CobolPreprocessor_NOSOURCE |
				CobolPreprocessor_NOSPIE |CobolPreprocessor_NOSQL |CobolPreprocessor_NOSQLC |
				CobolPreprocessor_NOSQLCCSID |CobolPreprocessor_NOSSR |CobolPreprocessor_NOSSRANGE |
				CobolPreprocessor_NOSTDTRUNC |CobolPreprocessor_NOSEQUENCE |CobolPreprocessor_NOTERM |
				CobolPreprocessor_NOTERMINAL |CobolPreprocessor_NOTEST |CobolPreprocessor_NOTHREAD |
				CobolPreprocessor_NOTRIG |CobolPreprocessor_NOVBREF |CobolPreprocessor_NOWORD |
				CobolPreprocessor_NOX |CobolPreprocessor_NOXREF |CobolPreprocessor_NOZWB |
				CobolPreprocessor_NS |CobolPreprocessor_NSEQ |CobolPreprocessor_NSYMBOL |
				CobolPreprocessor_NUM |CobolPreprocessor_NUMBER |CobolPreprocessor_NUMPROC |
				CobolPreprocessor_OBJ |CobolPreprocessor_OBJECT |CobolPreprocessor_OF |
				CobolPreprocessor_OFF |CobolPreprocessor_OFFSET |CobolPreprocessor_ON |
				CobolPreprocessor_OP |CobolPreprocessor_OPMARGINS |CobolPreprocessor_OPSEQUENCE |
				CobolPreprocessor_OPT |CobolPreprocessor_OPTFILE |CobolPreprocessor_OPTIMIZE |
				CobolPreprocessor_OPTIONS |CobolPreprocessor_OUT |CobolPreprocessor_OUTDD |
				CobolPreprocessor_PFD |CobolPreprocessor_PPTDBG |CobolPreprocessor_PGMN |
				CobolPreprocessor_PGMNAME |CobolPreprocessor_PROCESS |CobolPreprocessor_PROLOG |
				CobolPreprocessor_QUOTE |CobolPreprocessor_RENT |CobolPreprocessor_REPLACING |
				CobolPreprocessor_RMODE |CobolPreprocessor_RPARENCHAR |CobolPreprocessor_SEP |
				CobolPreprocessor_SEPARATE |CobolPreprocessor_SEQ |CobolPreprocessor_SEQUENCE |
				CobolPreprocessor_SHORT |CobolPreprocessor_SIZE |CobolPreprocessor_SOURCE |
				CobolPreprocessor_SP |CobolPreprocessor_SPACE |CobolPreprocessor_SPIE |
				CobolPreprocessor_SQL |CobolPreprocessor_SQLC |CobolPreprocessor_SQLCCSID |
				CobolPreprocessor_SS |CobolPreprocessor_SSR |CobolPreprocessor_SSRANGE |
				CobolPreprocessor_STD |CobolPreprocessor_SYSEIB |CobolPreprocessor_SZ |
				CobolPreprocessor_TERM |CobolPreprocessor_TERMINAL |CobolPreprocessor_TEST |
				CobolPreprocessor_THREAD |CobolPreprocessor_TITLE |CobolPreprocessor_TRIG |
				CobolPreprocessor_TRUNC |CobolPreprocessor_UE |CobolPreprocessor_UPPER |
				CobolPreprocessor_VBREF |CobolPreprocessor_WD |CobolPreprocessor_XMLPARSE |
				CobolPreprocessor_XMLSS |CobolPreprocessor_XOPTS |CobolPreprocessor_XREF |
				CobolPreprocessor_YEARWINDOW |CobolPreprocessor_YW |CobolPreprocessor_ZWB |
				CobolPreprocessor_C_CHAR |CobolPreprocessor_D_CHAR |CobolPreprocessor_E_CHAR |
				CobolPreprocessor_F_CHAR |CobolPreprocessor_H_CHAR |CobolPreprocessor_I_CHAR |
				CobolPreprocessor_M_CHAR |CobolPreprocessor_N_CHAR |CobolPreprocessor_Q_CHAR |
				CobolPreprocessor_S_CHAR |CobolPreprocessor_U_CHAR |CobolPreprocessor_W_CHAR |
				CobolPreprocessor_X_CHAR |CobolPreprocessor_COMMACHAR |CobolPreprocessor_DOT |
				CobolPreprocessor_NONNUMERICLITERAL |CobolPreprocessor_NUMERICLITERAL |
				CobolPreprocessor_IDENTIFIER |CobolPreprocessor_FILENAME |CobolPreprocessor_TEXT 
					=> {
						{
						/*InvokeRule charDataLine*/
						recog.base.set_state(648);
						recog.charDataLine()?;

						}
					}

				CobolPreprocessor_COPY 
					=> {
						{
						recog.base.set_state(649);
						recog.base.match_token(CobolPreprocessor_COPY,&mut recog.err_handler)?;

						}
					}

				CobolPreprocessor_REPLACE 
					=> {
						{
						recog.base.set_state(650);
						recog.base.match_token(CobolPreprocessor_REPLACE,&mut recog.err_handler)?;

						}
					}

				CobolPreprocessor_NEWLINE 
					=> {
						{
						recog.base.set_state(651);
						recog.base.match_token(CobolPreprocessor_NEWLINE,&mut recog.err_handler)?;

						}
					}

					_ => Err(ANTLRError::NoAltError(NoViableAltError::new(&mut recog.base)))?
				}
				}
				recog.base.set_state(654); 
				recog.err_handler.sync(&mut recog.base)?;
				_la = recog.base.input.la(1);
				if !((((_la) & !0x3f) == 0 && ((1usize << _la) & 4294705150) != 0) || ((((_la - 32)) & !0x3f) == 0 && ((1usize << (_la - 32)) & 3748659199) != 0) || ((((_la - 64)) & !0x3f) == 0 && ((1usize << (_la - 64)) & 4294959103) != 0) || ((((_la - 96)) & !0x3f) == 0 && ((1usize << (_la - 96)) & 4294967295) != 0) || ((((_la - 128)) & !0x3f) == 0 && ((1usize << (_la - 128)) & 4294967295) != 0) || ((((_la - 160)) & !0x3f) == 0 && ((1usize << (_la - 160)) & 4227858431) != 0) || ((((_la - 192)) & !0x3f) == 0 && ((1usize << (_la - 192)) & 4294967295) != 0) || ((((_la - 224)) & !0x3f) == 0 && ((1usize << (_la - 224)) & 4292747263) != 0) || ((((_la - 256)) & !0x3f) == 0 && ((1usize << (_la - 256)) & 3992977271) != 0) || ((((_la - 288)) & !0x3f) == 0 && ((1usize << (_la - 288)) & 19) != 0)) {break}
			}
			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule()?;

		Ok(_localctx)
	}
}
//------------------- charDataLine ----------------
pub type CharDataLineContextAll<'input> = CharDataLineContext<'input>;


pub type CharDataLineContext<'input> = BaseParserRuleContext<'input,CharDataLineContextExt<'input>>;

#[derive(Clone)]
pub struct CharDataLineContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> CobolPreprocessorParserContext<'input> for CharDataLineContext<'input>{}

impl<'input,'a> Listenable<dyn CobolPreprocessorListener<'input> + 'a> for CharDataLineContext<'input>{
		fn enter(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.enter_every_rule(self)?;
			listener.enter_charDataLine(self);
			Ok(())
		}fn exit(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.exit_charDataLine(self);
			listener.exit_every_rule(self)?;
			Ok(())
		}
}

impl<'input> CustomRuleContext<'input> for CharDataLineContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = CobolPreprocessorParserContextType;
	fn get_rule_index(&self) -> usize { RULE_charDataLine }
	//fn type_rule_index() -> usize where Self: Sized { RULE_charDataLine }
}
antlr4rust::tid!{CharDataLineContextExt<'a>}

impl<'input> CharDataLineContextExt<'input>{
	fn new(parent: Option<Rc<dyn CobolPreprocessorParserContext<'input> + 'input > >, invoking_state: i32) -> Rc<CharDataLineContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,CharDataLineContextExt{

				ph:PhantomData
			}),
		)
	}
}

pub trait CharDataLineContextAttrs<'input>: CobolPreprocessorParserContext<'input> + BorrowMut<CharDataLineContextExt<'input>>{

fn cobolWord_all(&self) ->  Vec<Rc<CobolWordContextAll<'input>>> where Self:Sized{
	self.children_of_type()
}
fn cobolWord(&self, i: usize) -> Option<Rc<CobolWordContextAll<'input>>> where Self:Sized{
	self.child_of_type(i)
}
fn literal_all(&self) ->  Vec<Rc<LiteralContextAll<'input>>> where Self:Sized{
	self.children_of_type()
}
fn literal(&self, i: usize) -> Option<Rc<LiteralContextAll<'input>>> where Self:Sized{
	self.child_of_type(i)
}
fn filename_all(&self) ->  Vec<Rc<FilenameContextAll<'input>>> where Self:Sized{
	self.children_of_type()
}
fn filename(&self, i: usize) -> Option<Rc<FilenameContextAll<'input>>> where Self:Sized{
	self.child_of_type(i)
}
/// Retrieves all `TerminalNode`s corresponding to token TEXT in current rule
fn TEXT_all(&self) -> Vec<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>>  where Self:Sized{
	self.children_of_type()
}
/// Retrieves 'i's TerminalNode corresponding to token TEXT, starting from 0.
/// Returns `None` if number of children corresponding to token TEXT is less or equal than `i`.
fn TEXT(&self, i: usize) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_TEXT, i)
}
/// Retrieves all `TerminalNode`s corresponding to token DOT in current rule
fn DOT_all(&self) -> Vec<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>>  where Self:Sized{
	self.children_of_type()
}
/// Retrieves 'i's TerminalNode corresponding to token DOT, starting from 0.
/// Returns `None` if number of children corresponding to token DOT is less or equal than `i`.
fn DOT(&self, i: usize) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_DOT, i)
}
/// Retrieves all `TerminalNode`s corresponding to token LPARENCHAR in current rule
fn LPARENCHAR_all(&self) -> Vec<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>>  where Self:Sized{
	self.children_of_type()
}
/// Retrieves 'i's TerminalNode corresponding to token LPARENCHAR, starting from 0.
/// Returns `None` if number of children corresponding to token LPARENCHAR is less or equal than `i`.
fn LPARENCHAR(&self, i: usize) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_LPARENCHAR, i)
}
/// Retrieves all `TerminalNode`s corresponding to token RPARENCHAR in current rule
fn RPARENCHAR_all(&self) -> Vec<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>>  where Self:Sized{
	self.children_of_type()
}
/// Retrieves 'i's TerminalNode corresponding to token RPARENCHAR, starting from 0.
/// Returns `None` if number of children corresponding to token RPARENCHAR is less or equal than `i`.
fn RPARENCHAR(&self, i: usize) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_RPARENCHAR, i)
}

}

impl<'input> CharDataLineContextAttrs<'input> for CharDataLineContext<'input>{}

impl<'input, I> CobolPreprocessorParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	pub fn charDataLine(&mut self,)
	-> Result<Rc<CharDataLineContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = CharDataLineContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 50, RULE_charDataLine);
        let mut _localctx: Rc<CharDataLineContextAll> = _localctx;
		let result: Result<(), ANTLRError> = (|| {

			let mut _alt: i32;
			//recog.base.enter_outer_alt(_localctx.clone(), 1)?;
			recog.base.enter_outer_alt(None, 1)?;
			{
			recog.base.set_state(663); 
			recog.err_handler.sync(&mut recog.base)?;
			_alt = 1;
			loop {
				match _alt {
				    x if x == 1=>
					{
					recog.base.set_state(663);
					recog.err_handler.sync(&mut recog.base)?;
					match recog.base.input.la(1) {
					CobolPreprocessor_ADATA |CobolPreprocessor_ADV |CobolPreprocessor_ALIAS |
					CobolPreprocessor_ANSI |CobolPreprocessor_ANY |CobolPreprocessor_APOST |
					CobolPreprocessor_AR |CobolPreprocessor_ARITH |CobolPreprocessor_AUTO |
					CobolPreprocessor_AWO |CobolPreprocessor_BIN |CobolPreprocessor_BLOCK0 |
					CobolPreprocessor_BUF |CobolPreprocessor_BUFSIZE |CobolPreprocessor_BY |
					CobolPreprocessor_CBL |CobolPreprocessor_CBLCARD |CobolPreprocessor_CO |
					CobolPreprocessor_COBOL2 |CobolPreprocessor_COBOL3 |CobolPreprocessor_CODEPAGE |
					CobolPreprocessor_COMPAT |CobolPreprocessor_COMPILE |CobolPreprocessor_CP |
					CobolPreprocessor_CPP |CobolPreprocessor_CPSM |CobolPreprocessor_CS |
					CobolPreprocessor_CURR |CobolPreprocessor_CURRENCY |CobolPreprocessor_DATA |
					CobolPreprocessor_DATEPROC |CobolPreprocessor_DBCS |CobolPreprocessor_DD |
					CobolPreprocessor_DEBUG |CobolPreprocessor_DECK |CobolPreprocessor_DIAGTRUNC |
					CobolPreprocessor_DLI |CobolPreprocessor_DLL |CobolPreprocessor_DP |
					CobolPreprocessor_DTR |CobolPreprocessor_DU |CobolPreprocessor_DUMP |
					CobolPreprocessor_DYN |CobolPreprocessor_DYNAM |CobolPreprocessor_EDF |
					CobolPreprocessor_EJECT |CobolPreprocessor_EJPD |CobolPreprocessor_EN |
					CobolPreprocessor_ENGLISH |CobolPreprocessor_EPILOG |CobolPreprocessor_EXCI |
					CobolPreprocessor_EXIT |CobolPreprocessor_EXP |CobolPreprocessor_EXPORTALL |
					CobolPreprocessor_EXTEND |CobolPreprocessor_FASTSRT |CobolPreprocessor_FLAG |
					CobolPreprocessor_FLAGSTD |CobolPreprocessor_FSRT |CobolPreprocessor_FULL |
					CobolPreprocessor_GDS |CobolPreprocessor_GRAPHIC |CobolPreprocessor_HOOK |
					CobolPreprocessor_IN |CobolPreprocessor_INTDATE |CobolPreprocessor_JA |
					CobolPreprocessor_JP |CobolPreprocessor_KA |CobolPreprocessor_LANG |
					CobolPreprocessor_LANGUAGE |CobolPreprocessor_LC |CobolPreprocessor_LENGTH |
					CobolPreprocessor_LIB |CobolPreprocessor_LILIAN |CobolPreprocessor_LIN |
					CobolPreprocessor_LINECOUNT |CobolPreprocessor_LINKAGE |CobolPreprocessor_LIST |
					CobolPreprocessor_LM |CobolPreprocessor_LONGMIXED |CobolPreprocessor_LONGUPPER |
					CobolPreprocessor_LU |CobolPreprocessor_MAP |CobolPreprocessor_MARGINS |
					CobolPreprocessor_MAX |CobolPreprocessor_MD |CobolPreprocessor_MDECK |
					CobolPreprocessor_MIG |CobolPreprocessor_MIXED |CobolPreprocessor_NAME |
					CobolPreprocessor_NAT |CobolPreprocessor_NATIONAL |CobolPreprocessor_NATLANG |
					CobolPreprocessor_NN |CobolPreprocessor_NO |CobolPreprocessor_NOADATA |
					CobolPreprocessor_NOADV |CobolPreprocessor_NOALIAS |CobolPreprocessor_NOAWO |
					CobolPreprocessor_NOBLOCK0 |CobolPreprocessor_NOC |CobolPreprocessor_NOCBLCARD |
					CobolPreprocessor_NOCICS |CobolPreprocessor_NOCMPR2 |CobolPreprocessor_NOCOMPILE |
					CobolPreprocessor_NOCPSM |CobolPreprocessor_NOCURR |CobolPreprocessor_NOCURRENCY |
					CobolPreprocessor_NOD |CobolPreprocessor_NODATEPROC |CobolPreprocessor_NODBCS |
					CobolPreprocessor_NODE |CobolPreprocessor_NODEBUG |CobolPreprocessor_NODECK |
					CobolPreprocessor_NODIAGTRUNC |CobolPreprocessor_NODLL |CobolPreprocessor_NODU |
					CobolPreprocessor_NODUMP |CobolPreprocessor_NODP |CobolPreprocessor_NODTR |
					CobolPreprocessor_NODYN |CobolPreprocessor_NODYNAM |CobolPreprocessor_NOEDF |
					CobolPreprocessor_NOEJPD |CobolPreprocessor_NOEPILOG |CobolPreprocessor_NOEXIT |
					CobolPreprocessor_NOEXP |CobolPreprocessor_NOEXPORTALL |CobolPreprocessor_NOF |
					CobolPreprocessor_NOFASTSRT |CobolPreprocessor_NOFEPI |CobolPreprocessor_NOFLAG |
					CobolPreprocessor_NOFLAGMIG |CobolPreprocessor_NOFLAGSTD |CobolPreprocessor_NOFSRT |
					CobolPreprocessor_NOGRAPHIC |CobolPreprocessor_NOHOOK |CobolPreprocessor_NOLENGTH |
					CobolPreprocessor_NOLIB |CobolPreprocessor_NOLINKAGE |CobolPreprocessor_NOLIST |
					CobolPreprocessor_NOMAP |CobolPreprocessor_NOMD |CobolPreprocessor_NOMDECK |
					CobolPreprocessor_NONAME |CobolPreprocessor_NONUM |CobolPreprocessor_NONUMBER |
					CobolPreprocessor_NOOBJ |CobolPreprocessor_NOOBJECT |CobolPreprocessor_NOOFF |
					CobolPreprocessor_NOOFFSET |CobolPreprocessor_NOOPSEQUENCE |CobolPreprocessor_NOOPT |
					CobolPreprocessor_NOOPTIMIZE |CobolPreprocessor_NOOPTIONS |CobolPreprocessor_NOP |
					CobolPreprocessor_NOPFD |CobolPreprocessor_NOPROLOG |CobolPreprocessor_NORENT |
					CobolPreprocessor_NOS |CobolPreprocessor_NOSEP |CobolPreprocessor_NOSEPARATE |
					CobolPreprocessor_NOSEQ |CobolPreprocessor_NOSOURCE |CobolPreprocessor_NOSPIE |
					CobolPreprocessor_NOSQL |CobolPreprocessor_NOSQLC |CobolPreprocessor_NOSQLCCSID |
					CobolPreprocessor_NOSSR |CobolPreprocessor_NOSSRANGE |CobolPreprocessor_NOSTDTRUNC |
					CobolPreprocessor_NOSEQUENCE |CobolPreprocessor_NOTERM |CobolPreprocessor_NOTERMINAL |
					CobolPreprocessor_NOTEST |CobolPreprocessor_NOTHREAD |CobolPreprocessor_NOTRIG |
					CobolPreprocessor_NOVBREF |CobolPreprocessor_NOWORD |CobolPreprocessor_NOX |
					CobolPreprocessor_NOXREF |CobolPreprocessor_NOZWB |CobolPreprocessor_NS |
					CobolPreprocessor_NSEQ |CobolPreprocessor_NSYMBOL |CobolPreprocessor_NUM |
					CobolPreprocessor_NUMBER |CobolPreprocessor_NUMPROC |CobolPreprocessor_OBJ |
					CobolPreprocessor_OBJECT |CobolPreprocessor_OF |CobolPreprocessor_OFF |
					CobolPreprocessor_OFFSET |CobolPreprocessor_ON |CobolPreprocessor_OP |
					CobolPreprocessor_OPMARGINS |CobolPreprocessor_OPSEQUENCE |CobolPreprocessor_OPT |
					CobolPreprocessor_OPTFILE |CobolPreprocessor_OPTIMIZE |CobolPreprocessor_OPTIONS |
					CobolPreprocessor_OUT |CobolPreprocessor_OUTDD |CobolPreprocessor_PFD |
					CobolPreprocessor_PPTDBG |CobolPreprocessor_PGMN |CobolPreprocessor_PGMNAME |
					CobolPreprocessor_PROCESS |CobolPreprocessor_PROLOG |CobolPreprocessor_QUOTE |
					CobolPreprocessor_RENT |CobolPreprocessor_REPLACING |CobolPreprocessor_RMODE |
					CobolPreprocessor_SEP |CobolPreprocessor_SEPARATE |CobolPreprocessor_SEQ |
					CobolPreprocessor_SEQUENCE |CobolPreprocessor_SHORT |CobolPreprocessor_SIZE |
					CobolPreprocessor_SOURCE |CobolPreprocessor_SP |CobolPreprocessor_SPACE |
					CobolPreprocessor_SPIE |CobolPreprocessor_SQL |CobolPreprocessor_SQLC |
					CobolPreprocessor_SQLCCSID |CobolPreprocessor_SS |CobolPreprocessor_SSR |
					CobolPreprocessor_SSRANGE |CobolPreprocessor_STD |CobolPreprocessor_SYSEIB |
					CobolPreprocessor_SZ |CobolPreprocessor_TERM |CobolPreprocessor_TERMINAL |
					CobolPreprocessor_TEST |CobolPreprocessor_THREAD |CobolPreprocessor_TITLE |
					CobolPreprocessor_TRIG |CobolPreprocessor_TRUNC |CobolPreprocessor_UE |
					CobolPreprocessor_UPPER |CobolPreprocessor_VBREF |CobolPreprocessor_WD |
					CobolPreprocessor_XMLPARSE |CobolPreprocessor_XMLSS |CobolPreprocessor_XOPTS |
					CobolPreprocessor_XREF |CobolPreprocessor_YEARWINDOW |CobolPreprocessor_YW |
					CobolPreprocessor_ZWB |CobolPreprocessor_C_CHAR |CobolPreprocessor_D_CHAR |
					CobolPreprocessor_E_CHAR |CobolPreprocessor_F_CHAR |CobolPreprocessor_H_CHAR |
					CobolPreprocessor_I_CHAR |CobolPreprocessor_M_CHAR |CobolPreprocessor_N_CHAR |
					CobolPreprocessor_Q_CHAR |CobolPreprocessor_S_CHAR |CobolPreprocessor_U_CHAR |
					CobolPreprocessor_W_CHAR |CobolPreprocessor_X_CHAR |CobolPreprocessor_COMMACHAR |
					CobolPreprocessor_IDENTIFIER 
						=> {
							{
							/*InvokeRule cobolWord*/
							recog.base.set_state(656);
							recog.cobolWord()?;

							}
						}

					CobolPreprocessor_NONNUMERICLITERAL |CobolPreprocessor_NUMERICLITERAL 
						=> {
							{
							/*InvokeRule literal*/
							recog.base.set_state(657);
							recog.literal()?;

							}
						}

					CobolPreprocessor_FILENAME 
						=> {
							{
							/*InvokeRule filename*/
							recog.base.set_state(658);
							recog.filename()?;

							}
						}

					CobolPreprocessor_TEXT 
						=> {
							{
							recog.base.set_state(659);
							recog.base.match_token(CobolPreprocessor_TEXT,&mut recog.err_handler)?;

							}
						}

					CobolPreprocessor_DOT 
						=> {
							{
							recog.base.set_state(660);
							recog.base.match_token(CobolPreprocessor_DOT,&mut recog.err_handler)?;

							}
						}

					CobolPreprocessor_LPARENCHAR 
						=> {
							{
							recog.base.set_state(661);
							recog.base.match_token(CobolPreprocessor_LPARENCHAR,&mut recog.err_handler)?;

							}
						}

					CobolPreprocessor_RPARENCHAR 
						=> {
							{
							recog.base.set_state(662);
							recog.base.match_token(CobolPreprocessor_RPARENCHAR,&mut recog.err_handler)?;

							}
						}

						_ => Err(ANTLRError::NoAltError(NoViableAltError::new(&mut recog.base)))?
					}
					}

				_ => Err(ANTLRError::NoAltError(NoViableAltError::new(&mut recog.base)))?
				}
				recog.base.set_state(665); 
				recog.err_handler.sync(&mut recog.base)?;
				_alt = recog.interpreter.adaptive_predict(72,&mut recog.base)?;
				if _alt==2 || _alt==INVALID_ALT { break }
			}
			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule()?;

		Ok(_localctx)
	}
}
//------------------- cobolWord ----------------
pub type CobolWordContextAll<'input> = CobolWordContext<'input>;


pub type CobolWordContext<'input> = BaseParserRuleContext<'input,CobolWordContextExt<'input>>;

#[derive(Clone)]
pub struct CobolWordContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> CobolPreprocessorParserContext<'input> for CobolWordContext<'input>{}

impl<'input,'a> Listenable<dyn CobolPreprocessorListener<'input> + 'a> for CobolWordContext<'input>{
		fn enter(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.enter_every_rule(self)?;
			listener.enter_cobolWord(self);
			Ok(())
		}fn exit(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.exit_cobolWord(self);
			listener.exit_every_rule(self)?;
			Ok(())
		}
}

impl<'input> CustomRuleContext<'input> for CobolWordContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = CobolPreprocessorParserContextType;
	fn get_rule_index(&self) -> usize { RULE_cobolWord }
	//fn type_rule_index() -> usize where Self: Sized { RULE_cobolWord }
}
antlr4rust::tid!{CobolWordContextExt<'a>}

impl<'input> CobolWordContextExt<'input>{
	fn new(parent: Option<Rc<dyn CobolPreprocessorParserContext<'input> + 'input > >, invoking_state: i32) -> Rc<CobolWordContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,CobolWordContextExt{

				ph:PhantomData
			}),
		)
	}
}

pub trait CobolWordContextAttrs<'input>: CobolPreprocessorParserContext<'input> + BorrowMut<CobolWordContextExt<'input>>{

/// Retrieves first TerminalNode corresponding to token IDENTIFIER
/// Returns `None` if there is no child corresponding to token IDENTIFIER
fn IDENTIFIER(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_IDENTIFIER, 0)
}
fn charDataKeyword(&self) -> Option<Rc<CharDataKeywordContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}

}

impl<'input> CobolWordContextAttrs<'input> for CobolWordContext<'input>{}

impl<'input, I> CobolPreprocessorParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	pub fn cobolWord(&mut self,)
	-> Result<Rc<CobolWordContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = CobolWordContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 52, RULE_cobolWord);
        let mut _localctx: Rc<CobolWordContextAll> = _localctx;
		let result: Result<(), ANTLRError> = (|| {

			recog.base.set_state(669);
			recog.err_handler.sync(&mut recog.base)?;
			match recog.base.input.la(1) {
			CobolPreprocessor_IDENTIFIER 
				=> {
					//recog.base.enter_outer_alt(_localctx.clone(), 1)?;
					recog.base.enter_outer_alt(None, 1)?;
					{
					recog.base.set_state(667);
					recog.base.match_token(CobolPreprocessor_IDENTIFIER,&mut recog.err_handler)?;

					}
				}

			CobolPreprocessor_ADATA |CobolPreprocessor_ADV |CobolPreprocessor_ALIAS |
			CobolPreprocessor_ANSI |CobolPreprocessor_ANY |CobolPreprocessor_APOST |
			CobolPreprocessor_AR |CobolPreprocessor_ARITH |CobolPreprocessor_AUTO |
			CobolPreprocessor_AWO |CobolPreprocessor_BIN |CobolPreprocessor_BLOCK0 |
			CobolPreprocessor_BUF |CobolPreprocessor_BUFSIZE |CobolPreprocessor_BY |
			CobolPreprocessor_CBL |CobolPreprocessor_CBLCARD |CobolPreprocessor_CO |
			CobolPreprocessor_COBOL2 |CobolPreprocessor_COBOL3 |CobolPreprocessor_CODEPAGE |
			CobolPreprocessor_COMPAT |CobolPreprocessor_COMPILE |CobolPreprocessor_CP |
			CobolPreprocessor_CPP |CobolPreprocessor_CPSM |CobolPreprocessor_CS |
			CobolPreprocessor_CURR |CobolPreprocessor_CURRENCY |CobolPreprocessor_DATA |
			CobolPreprocessor_DATEPROC |CobolPreprocessor_DBCS |CobolPreprocessor_DD |
			CobolPreprocessor_DEBUG |CobolPreprocessor_DECK |CobolPreprocessor_DIAGTRUNC |
			CobolPreprocessor_DLI |CobolPreprocessor_DLL |CobolPreprocessor_DP |CobolPreprocessor_DTR |
			CobolPreprocessor_DU |CobolPreprocessor_DUMP |CobolPreprocessor_DYN |
			CobolPreprocessor_DYNAM |CobolPreprocessor_EDF |CobolPreprocessor_EJECT |
			CobolPreprocessor_EJPD |CobolPreprocessor_EN |CobolPreprocessor_ENGLISH |
			CobolPreprocessor_EPILOG |CobolPreprocessor_EXCI |CobolPreprocessor_EXIT |
			CobolPreprocessor_EXP |CobolPreprocessor_EXPORTALL |CobolPreprocessor_EXTEND |
			CobolPreprocessor_FASTSRT |CobolPreprocessor_FLAG |CobolPreprocessor_FLAGSTD |
			CobolPreprocessor_FSRT |CobolPreprocessor_FULL |CobolPreprocessor_GDS |
			CobolPreprocessor_GRAPHIC |CobolPreprocessor_HOOK |CobolPreprocessor_IN |
			CobolPreprocessor_INTDATE |CobolPreprocessor_JA |CobolPreprocessor_JP |
			CobolPreprocessor_KA |CobolPreprocessor_LANG |CobolPreprocessor_LANGUAGE |
			CobolPreprocessor_LC |CobolPreprocessor_LENGTH |CobolPreprocessor_LIB |
			CobolPreprocessor_LILIAN |CobolPreprocessor_LIN |CobolPreprocessor_LINECOUNT |
			CobolPreprocessor_LINKAGE |CobolPreprocessor_LIST |CobolPreprocessor_LM |
			CobolPreprocessor_LONGMIXED |CobolPreprocessor_LONGUPPER |CobolPreprocessor_LU |
			CobolPreprocessor_MAP |CobolPreprocessor_MARGINS |CobolPreprocessor_MAX |
			CobolPreprocessor_MD |CobolPreprocessor_MDECK |CobolPreprocessor_MIG |
			CobolPreprocessor_MIXED |CobolPreprocessor_NAME |CobolPreprocessor_NAT |
			CobolPreprocessor_NATIONAL |CobolPreprocessor_NATLANG |CobolPreprocessor_NN |
			CobolPreprocessor_NO |CobolPreprocessor_NOADATA |CobolPreprocessor_NOADV |
			CobolPreprocessor_NOALIAS |CobolPreprocessor_NOAWO |CobolPreprocessor_NOBLOCK0 |
			CobolPreprocessor_NOC |CobolPreprocessor_NOCBLCARD |CobolPreprocessor_NOCICS |
			CobolPreprocessor_NOCMPR2 |CobolPreprocessor_NOCOMPILE |CobolPreprocessor_NOCPSM |
			CobolPreprocessor_NOCURR |CobolPreprocessor_NOCURRENCY |CobolPreprocessor_NOD |
			CobolPreprocessor_NODATEPROC |CobolPreprocessor_NODBCS |CobolPreprocessor_NODE |
			CobolPreprocessor_NODEBUG |CobolPreprocessor_NODECK |CobolPreprocessor_NODIAGTRUNC |
			CobolPreprocessor_NODLL |CobolPreprocessor_NODU |CobolPreprocessor_NODUMP |
			CobolPreprocessor_NODP |CobolPreprocessor_NODTR |CobolPreprocessor_NODYN |
			CobolPreprocessor_NODYNAM |CobolPreprocessor_NOEDF |CobolPreprocessor_NOEJPD |
			CobolPreprocessor_NOEPILOG |CobolPreprocessor_NOEXIT |CobolPreprocessor_NOEXP |
			CobolPreprocessor_NOEXPORTALL |CobolPreprocessor_NOF |CobolPreprocessor_NOFASTSRT |
			CobolPreprocessor_NOFEPI |CobolPreprocessor_NOFLAG |CobolPreprocessor_NOFLAGMIG |
			CobolPreprocessor_NOFLAGSTD |CobolPreprocessor_NOFSRT |CobolPreprocessor_NOGRAPHIC |
			CobolPreprocessor_NOHOOK |CobolPreprocessor_NOLENGTH |CobolPreprocessor_NOLIB |
			CobolPreprocessor_NOLINKAGE |CobolPreprocessor_NOLIST |CobolPreprocessor_NOMAP |
			CobolPreprocessor_NOMD |CobolPreprocessor_NOMDECK |CobolPreprocessor_NONAME |
			CobolPreprocessor_NONUM |CobolPreprocessor_NONUMBER |CobolPreprocessor_NOOBJ |
			CobolPreprocessor_NOOBJECT |CobolPreprocessor_NOOFF |CobolPreprocessor_NOOFFSET |
			CobolPreprocessor_NOOPSEQUENCE |CobolPreprocessor_NOOPT |CobolPreprocessor_NOOPTIMIZE |
			CobolPreprocessor_NOOPTIONS |CobolPreprocessor_NOP |CobolPreprocessor_NOPFD |
			CobolPreprocessor_NOPROLOG |CobolPreprocessor_NORENT |CobolPreprocessor_NOS |
			CobolPreprocessor_NOSEP |CobolPreprocessor_NOSEPARATE |CobolPreprocessor_NOSEQ |
			CobolPreprocessor_NOSOURCE |CobolPreprocessor_NOSPIE |CobolPreprocessor_NOSQL |
			CobolPreprocessor_NOSQLC |CobolPreprocessor_NOSQLCCSID |CobolPreprocessor_NOSSR |
			CobolPreprocessor_NOSSRANGE |CobolPreprocessor_NOSTDTRUNC |CobolPreprocessor_NOSEQUENCE |
			CobolPreprocessor_NOTERM |CobolPreprocessor_NOTERMINAL |CobolPreprocessor_NOTEST |
			CobolPreprocessor_NOTHREAD |CobolPreprocessor_NOTRIG |CobolPreprocessor_NOVBREF |
			CobolPreprocessor_NOWORD |CobolPreprocessor_NOX |CobolPreprocessor_NOXREF |
			CobolPreprocessor_NOZWB |CobolPreprocessor_NS |CobolPreprocessor_NSEQ |
			CobolPreprocessor_NSYMBOL |CobolPreprocessor_NUM |CobolPreprocessor_NUMBER |
			CobolPreprocessor_NUMPROC |CobolPreprocessor_OBJ |CobolPreprocessor_OBJECT |
			CobolPreprocessor_OF |CobolPreprocessor_OFF |CobolPreprocessor_OFFSET |
			CobolPreprocessor_ON |CobolPreprocessor_OP |CobolPreprocessor_OPMARGINS |
			CobolPreprocessor_OPSEQUENCE |CobolPreprocessor_OPT |CobolPreprocessor_OPTFILE |
			CobolPreprocessor_OPTIMIZE |CobolPreprocessor_OPTIONS |CobolPreprocessor_OUT |
			CobolPreprocessor_OUTDD |CobolPreprocessor_PFD |CobolPreprocessor_PPTDBG |
			CobolPreprocessor_PGMN |CobolPreprocessor_PGMNAME |CobolPreprocessor_PROCESS |
			CobolPreprocessor_PROLOG |CobolPreprocessor_QUOTE |CobolPreprocessor_RENT |
			CobolPreprocessor_REPLACING |CobolPreprocessor_RMODE |CobolPreprocessor_SEP |
			CobolPreprocessor_SEPARATE |CobolPreprocessor_SEQ |CobolPreprocessor_SEQUENCE |
			CobolPreprocessor_SHORT |CobolPreprocessor_SIZE |CobolPreprocessor_SOURCE |
			CobolPreprocessor_SP |CobolPreprocessor_SPACE |CobolPreprocessor_SPIE |
			CobolPreprocessor_SQL |CobolPreprocessor_SQLC |CobolPreprocessor_SQLCCSID |
			CobolPreprocessor_SS |CobolPreprocessor_SSR |CobolPreprocessor_SSRANGE |
			CobolPreprocessor_STD |CobolPreprocessor_SYSEIB |CobolPreprocessor_SZ |
			CobolPreprocessor_TERM |CobolPreprocessor_TERMINAL |CobolPreprocessor_TEST |
			CobolPreprocessor_THREAD |CobolPreprocessor_TITLE |CobolPreprocessor_TRIG |
			CobolPreprocessor_TRUNC |CobolPreprocessor_UE |CobolPreprocessor_UPPER |
			CobolPreprocessor_VBREF |CobolPreprocessor_WD |CobolPreprocessor_XMLPARSE |
			CobolPreprocessor_XMLSS |CobolPreprocessor_XOPTS |CobolPreprocessor_XREF |
			CobolPreprocessor_YEARWINDOW |CobolPreprocessor_YW |CobolPreprocessor_ZWB |
			CobolPreprocessor_C_CHAR |CobolPreprocessor_D_CHAR |CobolPreprocessor_E_CHAR |
			CobolPreprocessor_F_CHAR |CobolPreprocessor_H_CHAR |CobolPreprocessor_I_CHAR |
			CobolPreprocessor_M_CHAR |CobolPreprocessor_N_CHAR |CobolPreprocessor_Q_CHAR |
			CobolPreprocessor_S_CHAR |CobolPreprocessor_U_CHAR |CobolPreprocessor_W_CHAR |
			CobolPreprocessor_X_CHAR |CobolPreprocessor_COMMACHAR 
				=> {
					//recog.base.enter_outer_alt(_localctx.clone(), 2)?;
					recog.base.enter_outer_alt(None, 2)?;
					{
					/*InvokeRule charDataKeyword*/
					recog.base.set_state(668);
					recog.charDataKeyword()?;

					}
				}

				_ => Err(ANTLRError::NoAltError(NoViableAltError::new(&mut recog.base)))?
			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule()?;

		Ok(_localctx)
	}
}
//------------------- literal ----------------
pub type LiteralContextAll<'input> = LiteralContext<'input>;


pub type LiteralContext<'input> = BaseParserRuleContext<'input,LiteralContextExt<'input>>;

#[derive(Clone)]
pub struct LiteralContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> CobolPreprocessorParserContext<'input> for LiteralContext<'input>{}

impl<'input,'a> Listenable<dyn CobolPreprocessorListener<'input> + 'a> for LiteralContext<'input>{
		fn enter(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.enter_every_rule(self)?;
			listener.enter_literal(self);
			Ok(())
		}fn exit(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.exit_literal(self);
			listener.exit_every_rule(self)?;
			Ok(())
		}
}

impl<'input> CustomRuleContext<'input> for LiteralContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = CobolPreprocessorParserContextType;
	fn get_rule_index(&self) -> usize { RULE_literal }
	//fn type_rule_index() -> usize where Self: Sized { RULE_literal }
}
antlr4rust::tid!{LiteralContextExt<'a>}

impl<'input> LiteralContextExt<'input>{
	fn new(parent: Option<Rc<dyn CobolPreprocessorParserContext<'input> + 'input > >, invoking_state: i32) -> Rc<LiteralContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,LiteralContextExt{

				ph:PhantomData
			}),
		)
	}
}

pub trait LiteralContextAttrs<'input>: CobolPreprocessorParserContext<'input> + BorrowMut<LiteralContextExt<'input>>{

/// Retrieves first TerminalNode corresponding to token NONNUMERICLITERAL
/// Returns `None` if there is no child corresponding to token NONNUMERICLITERAL
fn NONNUMERICLITERAL(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NONNUMERICLITERAL, 0)
}
/// Retrieves first TerminalNode corresponding to token NUMERICLITERAL
/// Returns `None` if there is no child corresponding to token NUMERICLITERAL
fn NUMERICLITERAL(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NUMERICLITERAL, 0)
}

}

impl<'input> LiteralContextAttrs<'input> for LiteralContext<'input>{}

impl<'input, I> CobolPreprocessorParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	pub fn literal(&mut self,)
	-> Result<Rc<LiteralContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = LiteralContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 54, RULE_literal);
        let mut _localctx: Rc<LiteralContextAll> = _localctx;
		let mut _la: i32 = -1;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1)?;
			recog.base.enter_outer_alt(None, 1)?;
			{
			recog.base.set_state(671);
			_la = recog.base.input.la(1);
			if { !(_la==CobolPreprocessor_NONNUMERICLITERAL || _la==CobolPreprocessor_NUMERICLITERAL) } {
				recog.err_handler.recover_inline(&mut recog.base)?;

			}
			else {
				if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
				recog.err_handler.report_match(&mut recog.base);
				recog.base.consume(&mut recog.err_handler);
			}
			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule()?;

		Ok(_localctx)
	}
}
//------------------- filename ----------------
pub type FilenameContextAll<'input> = FilenameContext<'input>;


pub type FilenameContext<'input> = BaseParserRuleContext<'input,FilenameContextExt<'input>>;

#[derive(Clone)]
pub struct FilenameContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> CobolPreprocessorParserContext<'input> for FilenameContext<'input>{}

impl<'input,'a> Listenable<dyn CobolPreprocessorListener<'input> + 'a> for FilenameContext<'input>{
		fn enter(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.enter_every_rule(self)?;
			listener.enter_filename(self);
			Ok(())
		}fn exit(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.exit_filename(self);
			listener.exit_every_rule(self)?;
			Ok(())
		}
}

impl<'input> CustomRuleContext<'input> for FilenameContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = CobolPreprocessorParserContextType;
	fn get_rule_index(&self) -> usize { RULE_filename }
	//fn type_rule_index() -> usize where Self: Sized { RULE_filename }
}
antlr4rust::tid!{FilenameContextExt<'a>}

impl<'input> FilenameContextExt<'input>{
	fn new(parent: Option<Rc<dyn CobolPreprocessorParserContext<'input> + 'input > >, invoking_state: i32) -> Rc<FilenameContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,FilenameContextExt{

				ph:PhantomData
			}),
		)
	}
}

pub trait FilenameContextAttrs<'input>: CobolPreprocessorParserContext<'input> + BorrowMut<FilenameContextExt<'input>>{

/// Retrieves first TerminalNode corresponding to token FILENAME
/// Returns `None` if there is no child corresponding to token FILENAME
fn FILENAME(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_FILENAME, 0)
}

}

impl<'input> FilenameContextAttrs<'input> for FilenameContext<'input>{}

impl<'input, I> CobolPreprocessorParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	pub fn filename(&mut self,)
	-> Result<Rc<FilenameContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = FilenameContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 56, RULE_filename);
        let mut _localctx: Rc<FilenameContextAll> = _localctx;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1)?;
			recog.base.enter_outer_alt(None, 1)?;
			{
			recog.base.set_state(673);
			recog.base.match_token(CobolPreprocessor_FILENAME,&mut recog.err_handler)?;

			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule()?;

		Ok(_localctx)
	}
}
//------------------- charDataKeyword ----------------
pub type CharDataKeywordContextAll<'input> = CharDataKeywordContext<'input>;


pub type CharDataKeywordContext<'input> = BaseParserRuleContext<'input,CharDataKeywordContextExt<'input>>;

#[derive(Clone)]
pub struct CharDataKeywordContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> CobolPreprocessorParserContext<'input> for CharDataKeywordContext<'input>{}

impl<'input,'a> Listenable<dyn CobolPreprocessorListener<'input> + 'a> for CharDataKeywordContext<'input>{
		fn enter(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.enter_every_rule(self)?;
			listener.enter_charDataKeyword(self);
			Ok(())
		}fn exit(&self,listener: &mut (dyn CobolPreprocessorListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.exit_charDataKeyword(self);
			listener.exit_every_rule(self)?;
			Ok(())
		}
}

impl<'input> CustomRuleContext<'input> for CharDataKeywordContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = CobolPreprocessorParserContextType;
	fn get_rule_index(&self) -> usize { RULE_charDataKeyword }
	//fn type_rule_index() -> usize where Self: Sized { RULE_charDataKeyword }
}
antlr4rust::tid!{CharDataKeywordContextExt<'a>}

impl<'input> CharDataKeywordContextExt<'input>{
	fn new(parent: Option<Rc<dyn CobolPreprocessorParserContext<'input> + 'input > >, invoking_state: i32) -> Rc<CharDataKeywordContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,CharDataKeywordContextExt{

				ph:PhantomData
			}),
		)
	}
}

pub trait CharDataKeywordContextAttrs<'input>: CobolPreprocessorParserContext<'input> + BorrowMut<CharDataKeywordContextExt<'input>>{

/// Retrieves first TerminalNode corresponding to token ADATA
/// Returns `None` if there is no child corresponding to token ADATA
fn ADATA(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_ADATA, 0)
}
/// Retrieves first TerminalNode corresponding to token ADV
/// Returns `None` if there is no child corresponding to token ADV
fn ADV(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_ADV, 0)
}
/// Retrieves first TerminalNode corresponding to token ALIAS
/// Returns `None` if there is no child corresponding to token ALIAS
fn ALIAS(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_ALIAS, 0)
}
/// Retrieves first TerminalNode corresponding to token ANSI
/// Returns `None` if there is no child corresponding to token ANSI
fn ANSI(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_ANSI, 0)
}
/// Retrieves first TerminalNode corresponding to token ANY
/// Returns `None` if there is no child corresponding to token ANY
fn ANY(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_ANY, 0)
}
/// Retrieves first TerminalNode corresponding to token APOST
/// Returns `None` if there is no child corresponding to token APOST
fn APOST(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_APOST, 0)
}
/// Retrieves first TerminalNode corresponding to token AR
/// Returns `None` if there is no child corresponding to token AR
fn AR(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_AR, 0)
}
/// Retrieves first TerminalNode corresponding to token ARITH
/// Returns `None` if there is no child corresponding to token ARITH
fn ARITH(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_ARITH, 0)
}
/// Retrieves first TerminalNode corresponding to token AUTO
/// Returns `None` if there is no child corresponding to token AUTO
fn AUTO(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_AUTO, 0)
}
/// Retrieves first TerminalNode corresponding to token AWO
/// Returns `None` if there is no child corresponding to token AWO
fn AWO(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_AWO, 0)
}
/// Retrieves first TerminalNode corresponding to token BIN
/// Returns `None` if there is no child corresponding to token BIN
fn BIN(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_BIN, 0)
}
/// Retrieves first TerminalNode corresponding to token BLOCK0
/// Returns `None` if there is no child corresponding to token BLOCK0
fn BLOCK0(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_BLOCK0, 0)
}
/// Retrieves first TerminalNode corresponding to token BUF
/// Returns `None` if there is no child corresponding to token BUF
fn BUF(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_BUF, 0)
}
/// Retrieves first TerminalNode corresponding to token BUFSIZE
/// Returns `None` if there is no child corresponding to token BUFSIZE
fn BUFSIZE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_BUFSIZE, 0)
}
/// Retrieves first TerminalNode corresponding to token BY
/// Returns `None` if there is no child corresponding to token BY
fn BY(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_BY, 0)
}
/// Retrieves first TerminalNode corresponding to token CBL
/// Returns `None` if there is no child corresponding to token CBL
fn CBL(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_CBL, 0)
}
/// Retrieves first TerminalNode corresponding to token CBLCARD
/// Returns `None` if there is no child corresponding to token CBLCARD
fn CBLCARD(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_CBLCARD, 0)
}
/// Retrieves first TerminalNode corresponding to token CO
/// Returns `None` if there is no child corresponding to token CO
fn CO(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_CO, 0)
}
/// Retrieves first TerminalNode corresponding to token COBOL2
/// Returns `None` if there is no child corresponding to token COBOL2
fn COBOL2(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_COBOL2, 0)
}
/// Retrieves first TerminalNode corresponding to token COBOL3
/// Returns `None` if there is no child corresponding to token COBOL3
fn COBOL3(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_COBOL3, 0)
}
/// Retrieves first TerminalNode corresponding to token CODEPAGE
/// Returns `None` if there is no child corresponding to token CODEPAGE
fn CODEPAGE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_CODEPAGE, 0)
}
/// Retrieves first TerminalNode corresponding to token COMMACHAR
/// Returns `None` if there is no child corresponding to token COMMACHAR
fn COMMACHAR(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_COMMACHAR, 0)
}
/// Retrieves first TerminalNode corresponding to token COMPAT
/// Returns `None` if there is no child corresponding to token COMPAT
fn COMPAT(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_COMPAT, 0)
}
/// Retrieves first TerminalNode corresponding to token COMPILE
/// Returns `None` if there is no child corresponding to token COMPILE
fn COMPILE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_COMPILE, 0)
}
/// Retrieves first TerminalNode corresponding to token CP
/// Returns `None` if there is no child corresponding to token CP
fn CP(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_CP, 0)
}
/// Retrieves first TerminalNode corresponding to token CPP
/// Returns `None` if there is no child corresponding to token CPP
fn CPP(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_CPP, 0)
}
/// Retrieves first TerminalNode corresponding to token CPSM
/// Returns `None` if there is no child corresponding to token CPSM
fn CPSM(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_CPSM, 0)
}
/// Retrieves first TerminalNode corresponding to token CS
/// Returns `None` if there is no child corresponding to token CS
fn CS(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_CS, 0)
}
/// Retrieves first TerminalNode corresponding to token CURR
/// Returns `None` if there is no child corresponding to token CURR
fn CURR(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_CURR, 0)
}
/// Retrieves first TerminalNode corresponding to token CURRENCY
/// Returns `None` if there is no child corresponding to token CURRENCY
fn CURRENCY(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_CURRENCY, 0)
}
/// Retrieves first TerminalNode corresponding to token DATA
/// Returns `None` if there is no child corresponding to token DATA
fn DATA(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_DATA, 0)
}
/// Retrieves first TerminalNode corresponding to token DATEPROC
/// Returns `None` if there is no child corresponding to token DATEPROC
fn DATEPROC(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_DATEPROC, 0)
}
/// Retrieves first TerminalNode corresponding to token DBCS
/// Returns `None` if there is no child corresponding to token DBCS
fn DBCS(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_DBCS, 0)
}
/// Retrieves first TerminalNode corresponding to token DD
/// Returns `None` if there is no child corresponding to token DD
fn DD(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_DD, 0)
}
/// Retrieves first TerminalNode corresponding to token DEBUG
/// Returns `None` if there is no child corresponding to token DEBUG
fn DEBUG(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_DEBUG, 0)
}
/// Retrieves first TerminalNode corresponding to token DECK
/// Returns `None` if there is no child corresponding to token DECK
fn DECK(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_DECK, 0)
}
/// Retrieves first TerminalNode corresponding to token DIAGTRUNC
/// Returns `None` if there is no child corresponding to token DIAGTRUNC
fn DIAGTRUNC(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_DIAGTRUNC, 0)
}
/// Retrieves first TerminalNode corresponding to token DLI
/// Returns `None` if there is no child corresponding to token DLI
fn DLI(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_DLI, 0)
}
/// Retrieves first TerminalNode corresponding to token DLL
/// Returns `None` if there is no child corresponding to token DLL
fn DLL(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_DLL, 0)
}
/// Retrieves first TerminalNode corresponding to token DP
/// Returns `None` if there is no child corresponding to token DP
fn DP(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_DP, 0)
}
/// Retrieves first TerminalNode corresponding to token DTR
/// Returns `None` if there is no child corresponding to token DTR
fn DTR(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_DTR, 0)
}
/// Retrieves first TerminalNode corresponding to token DU
/// Returns `None` if there is no child corresponding to token DU
fn DU(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_DU, 0)
}
/// Retrieves first TerminalNode corresponding to token DUMP
/// Returns `None` if there is no child corresponding to token DUMP
fn DUMP(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_DUMP, 0)
}
/// Retrieves first TerminalNode corresponding to token DYN
/// Returns `None` if there is no child corresponding to token DYN
fn DYN(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_DYN, 0)
}
/// Retrieves first TerminalNode corresponding to token DYNAM
/// Returns `None` if there is no child corresponding to token DYNAM
fn DYNAM(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_DYNAM, 0)
}
/// Retrieves first TerminalNode corresponding to token EDF
/// Returns `None` if there is no child corresponding to token EDF
fn EDF(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_EDF, 0)
}
/// Retrieves first TerminalNode corresponding to token EJECT
/// Returns `None` if there is no child corresponding to token EJECT
fn EJECT(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_EJECT, 0)
}
/// Retrieves first TerminalNode corresponding to token EJPD
/// Returns `None` if there is no child corresponding to token EJPD
fn EJPD(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_EJPD, 0)
}
/// Retrieves first TerminalNode corresponding to token EN
/// Returns `None` if there is no child corresponding to token EN
fn EN(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_EN, 0)
}
/// Retrieves first TerminalNode corresponding to token ENGLISH
/// Returns `None` if there is no child corresponding to token ENGLISH
fn ENGLISH(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_ENGLISH, 0)
}
/// Retrieves first TerminalNode corresponding to token EPILOG
/// Returns `None` if there is no child corresponding to token EPILOG
fn EPILOG(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_EPILOG, 0)
}
/// Retrieves first TerminalNode corresponding to token EXCI
/// Returns `None` if there is no child corresponding to token EXCI
fn EXCI(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_EXCI, 0)
}
/// Retrieves first TerminalNode corresponding to token EXIT
/// Returns `None` if there is no child corresponding to token EXIT
fn EXIT(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_EXIT, 0)
}
/// Retrieves first TerminalNode corresponding to token EXP
/// Returns `None` if there is no child corresponding to token EXP
fn EXP(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_EXP, 0)
}
/// Retrieves first TerminalNode corresponding to token EXPORTALL
/// Returns `None` if there is no child corresponding to token EXPORTALL
fn EXPORTALL(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_EXPORTALL, 0)
}
/// Retrieves first TerminalNode corresponding to token EXTEND
/// Returns `None` if there is no child corresponding to token EXTEND
fn EXTEND(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_EXTEND, 0)
}
/// Retrieves first TerminalNode corresponding to token FASTSRT
/// Returns `None` if there is no child corresponding to token FASTSRT
fn FASTSRT(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_FASTSRT, 0)
}
/// Retrieves first TerminalNode corresponding to token FLAG
/// Returns `None` if there is no child corresponding to token FLAG
fn FLAG(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_FLAG, 0)
}
/// Retrieves first TerminalNode corresponding to token FLAGSTD
/// Returns `None` if there is no child corresponding to token FLAGSTD
fn FLAGSTD(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_FLAGSTD, 0)
}
/// Retrieves first TerminalNode corresponding to token FULL
/// Returns `None` if there is no child corresponding to token FULL
fn FULL(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_FULL, 0)
}
/// Retrieves first TerminalNode corresponding to token FSRT
/// Returns `None` if there is no child corresponding to token FSRT
fn FSRT(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_FSRT, 0)
}
/// Retrieves first TerminalNode corresponding to token GDS
/// Returns `None` if there is no child corresponding to token GDS
fn GDS(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_GDS, 0)
}
/// Retrieves first TerminalNode corresponding to token GRAPHIC
/// Returns `None` if there is no child corresponding to token GRAPHIC
fn GRAPHIC(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_GRAPHIC, 0)
}
/// Retrieves first TerminalNode corresponding to token HOOK
/// Returns `None` if there is no child corresponding to token HOOK
fn HOOK(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_HOOK, 0)
}
/// Retrieves first TerminalNode corresponding to token IN
/// Returns `None` if there is no child corresponding to token IN
fn IN(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_IN, 0)
}
/// Retrieves first TerminalNode corresponding to token INTDATE
/// Returns `None` if there is no child corresponding to token INTDATE
fn INTDATE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_INTDATE, 0)
}
/// Retrieves first TerminalNode corresponding to token JA
/// Returns `None` if there is no child corresponding to token JA
fn JA(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_JA, 0)
}
/// Retrieves first TerminalNode corresponding to token JP
/// Returns `None` if there is no child corresponding to token JP
fn JP(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_JP, 0)
}
/// Retrieves first TerminalNode corresponding to token KA
/// Returns `None` if there is no child corresponding to token KA
fn KA(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_KA, 0)
}
/// Retrieves first TerminalNode corresponding to token LANG
/// Returns `None` if there is no child corresponding to token LANG
fn LANG(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_LANG, 0)
}
/// Retrieves first TerminalNode corresponding to token LANGUAGE
/// Returns `None` if there is no child corresponding to token LANGUAGE
fn LANGUAGE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_LANGUAGE, 0)
}
/// Retrieves first TerminalNode corresponding to token LC
/// Returns `None` if there is no child corresponding to token LC
fn LC(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_LC, 0)
}
/// Retrieves first TerminalNode corresponding to token LENGTH
/// Returns `None` if there is no child corresponding to token LENGTH
fn LENGTH(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_LENGTH, 0)
}
/// Retrieves first TerminalNode corresponding to token LIB
/// Returns `None` if there is no child corresponding to token LIB
fn LIB(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_LIB, 0)
}
/// Retrieves first TerminalNode corresponding to token LILIAN
/// Returns `None` if there is no child corresponding to token LILIAN
fn LILIAN(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_LILIAN, 0)
}
/// Retrieves first TerminalNode corresponding to token LIN
/// Returns `None` if there is no child corresponding to token LIN
fn LIN(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_LIN, 0)
}
/// Retrieves first TerminalNode corresponding to token LINECOUNT
/// Returns `None` if there is no child corresponding to token LINECOUNT
fn LINECOUNT(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_LINECOUNT, 0)
}
/// Retrieves first TerminalNode corresponding to token LINKAGE
/// Returns `None` if there is no child corresponding to token LINKAGE
fn LINKAGE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_LINKAGE, 0)
}
/// Retrieves first TerminalNode corresponding to token LIST
/// Returns `None` if there is no child corresponding to token LIST
fn LIST(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_LIST, 0)
}
/// Retrieves first TerminalNode corresponding to token LM
/// Returns `None` if there is no child corresponding to token LM
fn LM(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_LM, 0)
}
/// Retrieves first TerminalNode corresponding to token LONGMIXED
/// Returns `None` if there is no child corresponding to token LONGMIXED
fn LONGMIXED(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_LONGMIXED, 0)
}
/// Retrieves first TerminalNode corresponding to token LONGUPPER
/// Returns `None` if there is no child corresponding to token LONGUPPER
fn LONGUPPER(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_LONGUPPER, 0)
}
/// Retrieves first TerminalNode corresponding to token LU
/// Returns `None` if there is no child corresponding to token LU
fn LU(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_LU, 0)
}
/// Retrieves first TerminalNode corresponding to token MAP
/// Returns `None` if there is no child corresponding to token MAP
fn MAP(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_MAP, 0)
}
/// Retrieves first TerminalNode corresponding to token MARGINS
/// Returns `None` if there is no child corresponding to token MARGINS
fn MARGINS(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_MARGINS, 0)
}
/// Retrieves first TerminalNode corresponding to token MAX
/// Returns `None` if there is no child corresponding to token MAX
fn MAX(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_MAX, 0)
}
/// Retrieves first TerminalNode corresponding to token MD
/// Returns `None` if there is no child corresponding to token MD
fn MD(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_MD, 0)
}
/// Retrieves first TerminalNode corresponding to token MDECK
/// Returns `None` if there is no child corresponding to token MDECK
fn MDECK(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_MDECK, 0)
}
/// Retrieves first TerminalNode corresponding to token MIG
/// Returns `None` if there is no child corresponding to token MIG
fn MIG(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_MIG, 0)
}
/// Retrieves first TerminalNode corresponding to token MIXED
/// Returns `None` if there is no child corresponding to token MIXED
fn MIXED(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_MIXED, 0)
}
/// Retrieves first TerminalNode corresponding to token NAME
/// Returns `None` if there is no child corresponding to token NAME
fn NAME(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NAME, 0)
}
/// Retrieves first TerminalNode corresponding to token NAT
/// Returns `None` if there is no child corresponding to token NAT
fn NAT(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NAT, 0)
}
/// Retrieves first TerminalNode corresponding to token NATIONAL
/// Returns `None` if there is no child corresponding to token NATIONAL
fn NATIONAL(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NATIONAL, 0)
}
/// Retrieves first TerminalNode corresponding to token NATLANG
/// Returns `None` if there is no child corresponding to token NATLANG
fn NATLANG(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NATLANG, 0)
}
/// Retrieves first TerminalNode corresponding to token NN
/// Returns `None` if there is no child corresponding to token NN
fn NN(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NN, 0)
}
/// Retrieves first TerminalNode corresponding to token NO
/// Returns `None` if there is no child corresponding to token NO
fn NO(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NO, 0)
}
/// Retrieves first TerminalNode corresponding to token NOADATA
/// Returns `None` if there is no child corresponding to token NOADATA
fn NOADATA(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOADATA, 0)
}
/// Retrieves first TerminalNode corresponding to token NOADV
/// Returns `None` if there is no child corresponding to token NOADV
fn NOADV(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOADV, 0)
}
/// Retrieves first TerminalNode corresponding to token NOALIAS
/// Returns `None` if there is no child corresponding to token NOALIAS
fn NOALIAS(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOALIAS, 0)
}
/// Retrieves first TerminalNode corresponding to token NOAWO
/// Returns `None` if there is no child corresponding to token NOAWO
fn NOAWO(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOAWO, 0)
}
/// Retrieves first TerminalNode corresponding to token NOBLOCK0
/// Returns `None` if there is no child corresponding to token NOBLOCK0
fn NOBLOCK0(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOBLOCK0, 0)
}
/// Retrieves first TerminalNode corresponding to token NOC
/// Returns `None` if there is no child corresponding to token NOC
fn NOC(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOC, 0)
}
/// Retrieves first TerminalNode corresponding to token NOCBLCARD
/// Returns `None` if there is no child corresponding to token NOCBLCARD
fn NOCBLCARD(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOCBLCARD, 0)
}
/// Retrieves first TerminalNode corresponding to token NOCICS
/// Returns `None` if there is no child corresponding to token NOCICS
fn NOCICS(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOCICS, 0)
}
/// Retrieves first TerminalNode corresponding to token NOCMPR2
/// Returns `None` if there is no child corresponding to token NOCMPR2
fn NOCMPR2(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOCMPR2, 0)
}
/// Retrieves first TerminalNode corresponding to token NOCOMPILE
/// Returns `None` if there is no child corresponding to token NOCOMPILE
fn NOCOMPILE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOCOMPILE, 0)
}
/// Retrieves first TerminalNode corresponding to token NOCPSM
/// Returns `None` if there is no child corresponding to token NOCPSM
fn NOCPSM(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOCPSM, 0)
}
/// Retrieves first TerminalNode corresponding to token NOCURR
/// Returns `None` if there is no child corresponding to token NOCURR
fn NOCURR(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOCURR, 0)
}
/// Retrieves first TerminalNode corresponding to token NOCURRENCY
/// Returns `None` if there is no child corresponding to token NOCURRENCY
fn NOCURRENCY(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOCURRENCY, 0)
}
/// Retrieves first TerminalNode corresponding to token NOD
/// Returns `None` if there is no child corresponding to token NOD
fn NOD(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOD, 0)
}
/// Retrieves first TerminalNode corresponding to token NODATEPROC
/// Returns `None` if there is no child corresponding to token NODATEPROC
fn NODATEPROC(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NODATEPROC, 0)
}
/// Retrieves first TerminalNode corresponding to token NODBCS
/// Returns `None` if there is no child corresponding to token NODBCS
fn NODBCS(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NODBCS, 0)
}
/// Retrieves first TerminalNode corresponding to token NODE
/// Returns `None` if there is no child corresponding to token NODE
fn NODE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NODE, 0)
}
/// Retrieves first TerminalNode corresponding to token NODEBUG
/// Returns `None` if there is no child corresponding to token NODEBUG
fn NODEBUG(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NODEBUG, 0)
}
/// Retrieves first TerminalNode corresponding to token NODECK
/// Returns `None` if there is no child corresponding to token NODECK
fn NODECK(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NODECK, 0)
}
/// Retrieves first TerminalNode corresponding to token NODIAGTRUNC
/// Returns `None` if there is no child corresponding to token NODIAGTRUNC
fn NODIAGTRUNC(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NODIAGTRUNC, 0)
}
/// Retrieves first TerminalNode corresponding to token NODLL
/// Returns `None` if there is no child corresponding to token NODLL
fn NODLL(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NODLL, 0)
}
/// Retrieves first TerminalNode corresponding to token NODU
/// Returns `None` if there is no child corresponding to token NODU
fn NODU(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NODU, 0)
}
/// Retrieves first TerminalNode corresponding to token NODUMP
/// Returns `None` if there is no child corresponding to token NODUMP
fn NODUMP(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NODUMP, 0)
}
/// Retrieves first TerminalNode corresponding to token NODP
/// Returns `None` if there is no child corresponding to token NODP
fn NODP(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NODP, 0)
}
/// Retrieves first TerminalNode corresponding to token NODTR
/// Returns `None` if there is no child corresponding to token NODTR
fn NODTR(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NODTR, 0)
}
/// Retrieves first TerminalNode corresponding to token NODYN
/// Returns `None` if there is no child corresponding to token NODYN
fn NODYN(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NODYN, 0)
}
/// Retrieves first TerminalNode corresponding to token NODYNAM
/// Returns `None` if there is no child corresponding to token NODYNAM
fn NODYNAM(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NODYNAM, 0)
}
/// Retrieves first TerminalNode corresponding to token NOEDF
/// Returns `None` if there is no child corresponding to token NOEDF
fn NOEDF(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOEDF, 0)
}
/// Retrieves first TerminalNode corresponding to token NOEJPD
/// Returns `None` if there is no child corresponding to token NOEJPD
fn NOEJPD(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOEJPD, 0)
}
/// Retrieves first TerminalNode corresponding to token NOEPILOG
/// Returns `None` if there is no child corresponding to token NOEPILOG
fn NOEPILOG(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOEPILOG, 0)
}
/// Retrieves first TerminalNode corresponding to token NOEXIT
/// Returns `None` if there is no child corresponding to token NOEXIT
fn NOEXIT(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOEXIT, 0)
}
/// Retrieves first TerminalNode corresponding to token NOEXP
/// Returns `None` if there is no child corresponding to token NOEXP
fn NOEXP(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOEXP, 0)
}
/// Retrieves first TerminalNode corresponding to token NOEXPORTALL
/// Returns `None` if there is no child corresponding to token NOEXPORTALL
fn NOEXPORTALL(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOEXPORTALL, 0)
}
/// Retrieves first TerminalNode corresponding to token NOF
/// Returns `None` if there is no child corresponding to token NOF
fn NOF(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOF, 0)
}
/// Retrieves first TerminalNode corresponding to token NOFASTSRT
/// Returns `None` if there is no child corresponding to token NOFASTSRT
fn NOFASTSRT(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOFASTSRT, 0)
}
/// Retrieves first TerminalNode corresponding to token NOFEPI
/// Returns `None` if there is no child corresponding to token NOFEPI
fn NOFEPI(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOFEPI, 0)
}
/// Retrieves first TerminalNode corresponding to token NOFLAG
/// Returns `None` if there is no child corresponding to token NOFLAG
fn NOFLAG(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOFLAG, 0)
}
/// Retrieves first TerminalNode corresponding to token NOFLAGMIG
/// Returns `None` if there is no child corresponding to token NOFLAGMIG
fn NOFLAGMIG(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOFLAGMIG, 0)
}
/// Retrieves first TerminalNode corresponding to token NOFLAGSTD
/// Returns `None` if there is no child corresponding to token NOFLAGSTD
fn NOFLAGSTD(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOFLAGSTD, 0)
}
/// Retrieves first TerminalNode corresponding to token NOFSRT
/// Returns `None` if there is no child corresponding to token NOFSRT
fn NOFSRT(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOFSRT, 0)
}
/// Retrieves first TerminalNode corresponding to token NOGRAPHIC
/// Returns `None` if there is no child corresponding to token NOGRAPHIC
fn NOGRAPHIC(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOGRAPHIC, 0)
}
/// Retrieves first TerminalNode corresponding to token NOHOOK
/// Returns `None` if there is no child corresponding to token NOHOOK
fn NOHOOK(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOHOOK, 0)
}
/// Retrieves first TerminalNode corresponding to token NOLENGTH
/// Returns `None` if there is no child corresponding to token NOLENGTH
fn NOLENGTH(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOLENGTH, 0)
}
/// Retrieves first TerminalNode corresponding to token NOLIB
/// Returns `None` if there is no child corresponding to token NOLIB
fn NOLIB(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOLIB, 0)
}
/// Retrieves first TerminalNode corresponding to token NOLINKAGE
/// Returns `None` if there is no child corresponding to token NOLINKAGE
fn NOLINKAGE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOLINKAGE, 0)
}
/// Retrieves first TerminalNode corresponding to token NOLIST
/// Returns `None` if there is no child corresponding to token NOLIST
fn NOLIST(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOLIST, 0)
}
/// Retrieves first TerminalNode corresponding to token NOMAP
/// Returns `None` if there is no child corresponding to token NOMAP
fn NOMAP(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOMAP, 0)
}
/// Retrieves first TerminalNode corresponding to token NOMD
/// Returns `None` if there is no child corresponding to token NOMD
fn NOMD(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOMD, 0)
}
/// Retrieves first TerminalNode corresponding to token NOMDECK
/// Returns `None` if there is no child corresponding to token NOMDECK
fn NOMDECK(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOMDECK, 0)
}
/// Retrieves first TerminalNode corresponding to token NONAME
/// Returns `None` if there is no child corresponding to token NONAME
fn NONAME(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NONAME, 0)
}
/// Retrieves first TerminalNode corresponding to token NONUM
/// Returns `None` if there is no child corresponding to token NONUM
fn NONUM(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NONUM, 0)
}
/// Retrieves first TerminalNode corresponding to token NONUMBER
/// Returns `None` if there is no child corresponding to token NONUMBER
fn NONUMBER(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NONUMBER, 0)
}
/// Retrieves first TerminalNode corresponding to token NOOBJ
/// Returns `None` if there is no child corresponding to token NOOBJ
fn NOOBJ(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOOBJ, 0)
}
/// Retrieves first TerminalNode corresponding to token NOOBJECT
/// Returns `None` if there is no child corresponding to token NOOBJECT
fn NOOBJECT(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOOBJECT, 0)
}
/// Retrieves first TerminalNode corresponding to token NOOFF
/// Returns `None` if there is no child corresponding to token NOOFF
fn NOOFF(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOOFF, 0)
}
/// Retrieves first TerminalNode corresponding to token NOOFFSET
/// Returns `None` if there is no child corresponding to token NOOFFSET
fn NOOFFSET(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOOFFSET, 0)
}
/// Retrieves first TerminalNode corresponding to token NOOPSEQUENCE
/// Returns `None` if there is no child corresponding to token NOOPSEQUENCE
fn NOOPSEQUENCE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOOPSEQUENCE, 0)
}
/// Retrieves first TerminalNode corresponding to token NOOPT
/// Returns `None` if there is no child corresponding to token NOOPT
fn NOOPT(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOOPT, 0)
}
/// Retrieves first TerminalNode corresponding to token NOOPTIMIZE
/// Returns `None` if there is no child corresponding to token NOOPTIMIZE
fn NOOPTIMIZE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOOPTIMIZE, 0)
}
/// Retrieves first TerminalNode corresponding to token NOOPTIONS
/// Returns `None` if there is no child corresponding to token NOOPTIONS
fn NOOPTIONS(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOOPTIONS, 0)
}
/// Retrieves first TerminalNode corresponding to token NOP
/// Returns `None` if there is no child corresponding to token NOP
fn NOP(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOP, 0)
}
/// Retrieves first TerminalNode corresponding to token NOPFD
/// Returns `None` if there is no child corresponding to token NOPFD
fn NOPFD(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOPFD, 0)
}
/// Retrieves first TerminalNode corresponding to token NOPROLOG
/// Returns `None` if there is no child corresponding to token NOPROLOG
fn NOPROLOG(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOPROLOG, 0)
}
/// Retrieves first TerminalNode corresponding to token NORENT
/// Returns `None` if there is no child corresponding to token NORENT
fn NORENT(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NORENT, 0)
}
/// Retrieves first TerminalNode corresponding to token NOS
/// Returns `None` if there is no child corresponding to token NOS
fn NOS(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOS, 0)
}
/// Retrieves first TerminalNode corresponding to token NOSEP
/// Returns `None` if there is no child corresponding to token NOSEP
fn NOSEP(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOSEP, 0)
}
/// Retrieves first TerminalNode corresponding to token NOSEPARATE
/// Returns `None` if there is no child corresponding to token NOSEPARATE
fn NOSEPARATE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOSEPARATE, 0)
}
/// Retrieves first TerminalNode corresponding to token NOSEQ
/// Returns `None` if there is no child corresponding to token NOSEQ
fn NOSEQ(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOSEQ, 0)
}
/// Retrieves first TerminalNode corresponding to token NOSEQUENCE
/// Returns `None` if there is no child corresponding to token NOSEQUENCE
fn NOSEQUENCE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOSEQUENCE, 0)
}
/// Retrieves first TerminalNode corresponding to token NOSOURCE
/// Returns `None` if there is no child corresponding to token NOSOURCE
fn NOSOURCE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOSOURCE, 0)
}
/// Retrieves first TerminalNode corresponding to token NOSPIE
/// Returns `None` if there is no child corresponding to token NOSPIE
fn NOSPIE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOSPIE, 0)
}
/// Retrieves first TerminalNode corresponding to token NOSQL
/// Returns `None` if there is no child corresponding to token NOSQL
fn NOSQL(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOSQL, 0)
}
/// Retrieves first TerminalNode corresponding to token NOSQLC
/// Returns `None` if there is no child corresponding to token NOSQLC
fn NOSQLC(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOSQLC, 0)
}
/// Retrieves first TerminalNode corresponding to token NOSQLCCSID
/// Returns `None` if there is no child corresponding to token NOSQLCCSID
fn NOSQLCCSID(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOSQLCCSID, 0)
}
/// Retrieves first TerminalNode corresponding to token NOSSR
/// Returns `None` if there is no child corresponding to token NOSSR
fn NOSSR(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOSSR, 0)
}
/// Retrieves first TerminalNode corresponding to token NOSSRANGE
/// Returns `None` if there is no child corresponding to token NOSSRANGE
fn NOSSRANGE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOSSRANGE, 0)
}
/// Retrieves first TerminalNode corresponding to token NOSTDTRUNC
/// Returns `None` if there is no child corresponding to token NOSTDTRUNC
fn NOSTDTRUNC(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOSTDTRUNC, 0)
}
/// Retrieves first TerminalNode corresponding to token NOTERM
/// Returns `None` if there is no child corresponding to token NOTERM
fn NOTERM(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOTERM, 0)
}
/// Retrieves first TerminalNode corresponding to token NOTERMINAL
/// Returns `None` if there is no child corresponding to token NOTERMINAL
fn NOTERMINAL(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOTERMINAL, 0)
}
/// Retrieves first TerminalNode corresponding to token NOTEST
/// Returns `None` if there is no child corresponding to token NOTEST
fn NOTEST(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOTEST, 0)
}
/// Retrieves first TerminalNode corresponding to token NOTHREAD
/// Returns `None` if there is no child corresponding to token NOTHREAD
fn NOTHREAD(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOTHREAD, 0)
}
/// Retrieves first TerminalNode corresponding to token NOTRIG
/// Returns `None` if there is no child corresponding to token NOTRIG
fn NOTRIG(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOTRIG, 0)
}
/// Retrieves first TerminalNode corresponding to token NOVBREF
/// Returns `None` if there is no child corresponding to token NOVBREF
fn NOVBREF(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOVBREF, 0)
}
/// Retrieves first TerminalNode corresponding to token NOWORD
/// Returns `None` if there is no child corresponding to token NOWORD
fn NOWORD(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOWORD, 0)
}
/// Retrieves first TerminalNode corresponding to token NOX
/// Returns `None` if there is no child corresponding to token NOX
fn NOX(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOX, 0)
}
/// Retrieves first TerminalNode corresponding to token NOXREF
/// Returns `None` if there is no child corresponding to token NOXREF
fn NOXREF(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOXREF, 0)
}
/// Retrieves first TerminalNode corresponding to token NOZWB
/// Returns `None` if there is no child corresponding to token NOZWB
fn NOZWB(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NOZWB, 0)
}
/// Retrieves first TerminalNode corresponding to token NSEQ
/// Returns `None` if there is no child corresponding to token NSEQ
fn NSEQ(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NSEQ, 0)
}
/// Retrieves first TerminalNode corresponding to token NSYMBOL
/// Returns `None` if there is no child corresponding to token NSYMBOL
fn NSYMBOL(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NSYMBOL, 0)
}
/// Retrieves first TerminalNode corresponding to token NS
/// Returns `None` if there is no child corresponding to token NS
fn NS(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NS, 0)
}
/// Retrieves first TerminalNode corresponding to token NUM
/// Returns `None` if there is no child corresponding to token NUM
fn NUM(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NUM, 0)
}
/// Retrieves first TerminalNode corresponding to token NUMBER
/// Returns `None` if there is no child corresponding to token NUMBER
fn NUMBER(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NUMBER, 0)
}
/// Retrieves first TerminalNode corresponding to token NUMPROC
/// Returns `None` if there is no child corresponding to token NUMPROC
fn NUMPROC(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_NUMPROC, 0)
}
/// Retrieves first TerminalNode corresponding to token OBJ
/// Returns `None` if there is no child corresponding to token OBJ
fn OBJ(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_OBJ, 0)
}
/// Retrieves first TerminalNode corresponding to token OBJECT
/// Returns `None` if there is no child corresponding to token OBJECT
fn OBJECT(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_OBJECT, 0)
}
/// Retrieves first TerminalNode corresponding to token ON
/// Returns `None` if there is no child corresponding to token ON
fn ON(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_ON, 0)
}
/// Retrieves first TerminalNode corresponding to token OF
/// Returns `None` if there is no child corresponding to token OF
fn OF(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_OF, 0)
}
/// Retrieves first TerminalNode corresponding to token OFF
/// Returns `None` if there is no child corresponding to token OFF
fn OFF(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_OFF, 0)
}
/// Retrieves first TerminalNode corresponding to token OFFSET
/// Returns `None` if there is no child corresponding to token OFFSET
fn OFFSET(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_OFFSET, 0)
}
/// Retrieves first TerminalNode corresponding to token OPMARGINS
/// Returns `None` if there is no child corresponding to token OPMARGINS
fn OPMARGINS(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_OPMARGINS, 0)
}
/// Retrieves first TerminalNode corresponding to token OPSEQUENCE
/// Returns `None` if there is no child corresponding to token OPSEQUENCE
fn OPSEQUENCE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_OPSEQUENCE, 0)
}
/// Retrieves first TerminalNode corresponding to token OPTIMIZE
/// Returns `None` if there is no child corresponding to token OPTIMIZE
fn OPTIMIZE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_OPTIMIZE, 0)
}
/// Retrieves first TerminalNode corresponding to token OP
/// Returns `None` if there is no child corresponding to token OP
fn OP(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_OP, 0)
}
/// Retrieves first TerminalNode corresponding to token OPT
/// Returns `None` if there is no child corresponding to token OPT
fn OPT(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_OPT, 0)
}
/// Retrieves first TerminalNode corresponding to token OPTFILE
/// Returns `None` if there is no child corresponding to token OPTFILE
fn OPTFILE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_OPTFILE, 0)
}
/// Retrieves first TerminalNode corresponding to token OPTIONS
/// Returns `None` if there is no child corresponding to token OPTIONS
fn OPTIONS(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_OPTIONS, 0)
}
/// Retrieves first TerminalNode corresponding to token OUT
/// Returns `None` if there is no child corresponding to token OUT
fn OUT(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_OUT, 0)
}
/// Retrieves first TerminalNode corresponding to token OUTDD
/// Returns `None` if there is no child corresponding to token OUTDD
fn OUTDD(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_OUTDD, 0)
}
/// Retrieves first TerminalNode corresponding to token PFD
/// Returns `None` if there is no child corresponding to token PFD
fn PFD(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_PFD, 0)
}
/// Retrieves first TerminalNode corresponding to token PGMN
/// Returns `None` if there is no child corresponding to token PGMN
fn PGMN(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_PGMN, 0)
}
/// Retrieves first TerminalNode corresponding to token PGMNAME
/// Returns `None` if there is no child corresponding to token PGMNAME
fn PGMNAME(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_PGMNAME, 0)
}
/// Retrieves first TerminalNode corresponding to token PPTDBG
/// Returns `None` if there is no child corresponding to token PPTDBG
fn PPTDBG(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_PPTDBG, 0)
}
/// Retrieves first TerminalNode corresponding to token PROCESS
/// Returns `None` if there is no child corresponding to token PROCESS
fn PROCESS(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_PROCESS, 0)
}
/// Retrieves first TerminalNode corresponding to token PROLOG
/// Returns `None` if there is no child corresponding to token PROLOG
fn PROLOG(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_PROLOG, 0)
}
/// Retrieves first TerminalNode corresponding to token QUOTE
/// Returns `None` if there is no child corresponding to token QUOTE
fn QUOTE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_QUOTE, 0)
}
/// Retrieves first TerminalNode corresponding to token RENT
/// Returns `None` if there is no child corresponding to token RENT
fn RENT(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_RENT, 0)
}
/// Retrieves first TerminalNode corresponding to token REPLACING
/// Returns `None` if there is no child corresponding to token REPLACING
fn REPLACING(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_REPLACING, 0)
}
/// Retrieves first TerminalNode corresponding to token RMODE
/// Returns `None` if there is no child corresponding to token RMODE
fn RMODE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_RMODE, 0)
}
/// Retrieves first TerminalNode corresponding to token SEQ
/// Returns `None` if there is no child corresponding to token SEQ
fn SEQ(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_SEQ, 0)
}
/// Retrieves first TerminalNode corresponding to token SEQUENCE
/// Returns `None` if there is no child corresponding to token SEQUENCE
fn SEQUENCE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_SEQUENCE, 0)
}
/// Retrieves first TerminalNode corresponding to token SEP
/// Returns `None` if there is no child corresponding to token SEP
fn SEP(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_SEP, 0)
}
/// Retrieves first TerminalNode corresponding to token SEPARATE
/// Returns `None` if there is no child corresponding to token SEPARATE
fn SEPARATE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_SEPARATE, 0)
}
/// Retrieves first TerminalNode corresponding to token SHORT
/// Returns `None` if there is no child corresponding to token SHORT
fn SHORT(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_SHORT, 0)
}
/// Retrieves first TerminalNode corresponding to token SIZE
/// Returns `None` if there is no child corresponding to token SIZE
fn SIZE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_SIZE, 0)
}
/// Retrieves first TerminalNode corresponding to token SOURCE
/// Returns `None` if there is no child corresponding to token SOURCE
fn SOURCE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_SOURCE, 0)
}
/// Retrieves first TerminalNode corresponding to token SP
/// Returns `None` if there is no child corresponding to token SP
fn SP(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_SP, 0)
}
/// Retrieves first TerminalNode corresponding to token SPACE
/// Returns `None` if there is no child corresponding to token SPACE
fn SPACE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_SPACE, 0)
}
/// Retrieves first TerminalNode corresponding to token SPIE
/// Returns `None` if there is no child corresponding to token SPIE
fn SPIE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_SPIE, 0)
}
/// Retrieves first TerminalNode corresponding to token SQL
/// Returns `None` if there is no child corresponding to token SQL
fn SQL(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_SQL, 0)
}
/// Retrieves first TerminalNode corresponding to token SQLC
/// Returns `None` if there is no child corresponding to token SQLC
fn SQLC(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_SQLC, 0)
}
/// Retrieves first TerminalNode corresponding to token SQLCCSID
/// Returns `None` if there is no child corresponding to token SQLCCSID
fn SQLCCSID(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_SQLCCSID, 0)
}
/// Retrieves first TerminalNode corresponding to token SS
/// Returns `None` if there is no child corresponding to token SS
fn SS(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_SS, 0)
}
/// Retrieves first TerminalNode corresponding to token SSR
/// Returns `None` if there is no child corresponding to token SSR
fn SSR(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_SSR, 0)
}
/// Retrieves first TerminalNode corresponding to token SSRANGE
/// Returns `None` if there is no child corresponding to token SSRANGE
fn SSRANGE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_SSRANGE, 0)
}
/// Retrieves first TerminalNode corresponding to token STD
/// Returns `None` if there is no child corresponding to token STD
fn STD(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_STD, 0)
}
/// Retrieves first TerminalNode corresponding to token SYSEIB
/// Returns `None` if there is no child corresponding to token SYSEIB
fn SYSEIB(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_SYSEIB, 0)
}
/// Retrieves first TerminalNode corresponding to token SZ
/// Returns `None` if there is no child corresponding to token SZ
fn SZ(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_SZ, 0)
}
/// Retrieves first TerminalNode corresponding to token TERM
/// Returns `None` if there is no child corresponding to token TERM
fn TERM(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_TERM, 0)
}
/// Retrieves first TerminalNode corresponding to token TERMINAL
/// Returns `None` if there is no child corresponding to token TERMINAL
fn TERMINAL(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_TERMINAL, 0)
}
/// Retrieves first TerminalNode corresponding to token TEST
/// Returns `None` if there is no child corresponding to token TEST
fn TEST(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_TEST, 0)
}
/// Retrieves first TerminalNode corresponding to token THREAD
/// Returns `None` if there is no child corresponding to token THREAD
fn THREAD(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_THREAD, 0)
}
/// Retrieves first TerminalNode corresponding to token TITLE
/// Returns `None` if there is no child corresponding to token TITLE
fn TITLE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_TITLE, 0)
}
/// Retrieves first TerminalNode corresponding to token TRIG
/// Returns `None` if there is no child corresponding to token TRIG
fn TRIG(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_TRIG, 0)
}
/// Retrieves first TerminalNode corresponding to token TRUNC
/// Returns `None` if there is no child corresponding to token TRUNC
fn TRUNC(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_TRUNC, 0)
}
/// Retrieves first TerminalNode corresponding to token UE
/// Returns `None` if there is no child corresponding to token UE
fn UE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_UE, 0)
}
/// Retrieves first TerminalNode corresponding to token UPPER
/// Returns `None` if there is no child corresponding to token UPPER
fn UPPER(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_UPPER, 0)
}
/// Retrieves first TerminalNode corresponding to token VBREF
/// Returns `None` if there is no child corresponding to token VBREF
fn VBREF(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_VBREF, 0)
}
/// Retrieves first TerminalNode corresponding to token WD
/// Returns `None` if there is no child corresponding to token WD
fn WD(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_WD, 0)
}
/// Retrieves first TerminalNode corresponding to token XMLPARSE
/// Returns `None` if there is no child corresponding to token XMLPARSE
fn XMLPARSE(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_XMLPARSE, 0)
}
/// Retrieves first TerminalNode corresponding to token XMLSS
/// Returns `None` if there is no child corresponding to token XMLSS
fn XMLSS(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_XMLSS, 0)
}
/// Retrieves first TerminalNode corresponding to token XOPTS
/// Returns `None` if there is no child corresponding to token XOPTS
fn XOPTS(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_XOPTS, 0)
}
/// Retrieves first TerminalNode corresponding to token XREF
/// Returns `None` if there is no child corresponding to token XREF
fn XREF(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_XREF, 0)
}
/// Retrieves first TerminalNode corresponding to token YEARWINDOW
/// Returns `None` if there is no child corresponding to token YEARWINDOW
fn YEARWINDOW(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_YEARWINDOW, 0)
}
/// Retrieves first TerminalNode corresponding to token YW
/// Returns `None` if there is no child corresponding to token YW
fn YW(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_YW, 0)
}
/// Retrieves first TerminalNode corresponding to token ZWB
/// Returns `None` if there is no child corresponding to token ZWB
fn ZWB(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_ZWB, 0)
}
/// Retrieves first TerminalNode corresponding to token C_CHAR
/// Returns `None` if there is no child corresponding to token C_CHAR
fn C_CHAR(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_C_CHAR, 0)
}
/// Retrieves first TerminalNode corresponding to token D_CHAR
/// Returns `None` if there is no child corresponding to token D_CHAR
fn D_CHAR(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_D_CHAR, 0)
}
/// Retrieves first TerminalNode corresponding to token E_CHAR
/// Returns `None` if there is no child corresponding to token E_CHAR
fn E_CHAR(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_E_CHAR, 0)
}
/// Retrieves first TerminalNode corresponding to token F_CHAR
/// Returns `None` if there is no child corresponding to token F_CHAR
fn F_CHAR(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_F_CHAR, 0)
}
/// Retrieves first TerminalNode corresponding to token H_CHAR
/// Returns `None` if there is no child corresponding to token H_CHAR
fn H_CHAR(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_H_CHAR, 0)
}
/// Retrieves first TerminalNode corresponding to token I_CHAR
/// Returns `None` if there is no child corresponding to token I_CHAR
fn I_CHAR(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_I_CHAR, 0)
}
/// Retrieves first TerminalNode corresponding to token M_CHAR
/// Returns `None` if there is no child corresponding to token M_CHAR
fn M_CHAR(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_M_CHAR, 0)
}
/// Retrieves first TerminalNode corresponding to token N_CHAR
/// Returns `None` if there is no child corresponding to token N_CHAR
fn N_CHAR(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_N_CHAR, 0)
}
/// Retrieves first TerminalNode corresponding to token Q_CHAR
/// Returns `None` if there is no child corresponding to token Q_CHAR
fn Q_CHAR(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_Q_CHAR, 0)
}
/// Retrieves first TerminalNode corresponding to token S_CHAR
/// Returns `None` if there is no child corresponding to token S_CHAR
fn S_CHAR(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_S_CHAR, 0)
}
/// Retrieves first TerminalNode corresponding to token U_CHAR
/// Returns `None` if there is no child corresponding to token U_CHAR
fn U_CHAR(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_U_CHAR, 0)
}
/// Retrieves first TerminalNode corresponding to token W_CHAR
/// Returns `None` if there is no child corresponding to token W_CHAR
fn W_CHAR(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_W_CHAR, 0)
}
/// Retrieves first TerminalNode corresponding to token X_CHAR
/// Returns `None` if there is no child corresponding to token X_CHAR
fn X_CHAR(&self) -> Option<Rc<TerminalNode<'input,CobolPreprocessorParserContextType>>> where Self:Sized{
	self.get_token(CobolPreprocessor_X_CHAR, 0)
}

}

impl<'input> CharDataKeywordContextAttrs<'input> for CharDataKeywordContext<'input>{}

impl<'input, I> CobolPreprocessorParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	pub fn charDataKeyword(&mut self,)
	-> Result<Rc<CharDataKeywordContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = CharDataKeywordContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 58, RULE_charDataKeyword);
        let mut _localctx: Rc<CharDataKeywordContextAll> = _localctx;
		let mut _la: i32 = -1;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1)?;
			recog.base.enter_outer_alt(None, 1)?;
			{
			recog.base.set_state(675);
			_la = recog.base.input.la(1);
			if { !((((_la) & !0x3f) == 0 && ((1usize << _la) & 4261150718) != 0) || ((((_la - 32)) & !0x3f) == 0 && ((1usize << (_la - 32)) & 3748659199) != 0) || ((((_la - 64)) & !0x3f) == 0 && ((1usize << (_la - 64)) & 4278181887) != 0) || ((((_la - 96)) & !0x3f) == 0 && ((1usize << (_la - 96)) & 4294967295) != 0) || ((((_la - 128)) & !0x3f) == 0 && ((1usize << (_la - 128)) & 4294967295) != 0) || ((((_la - 160)) & !0x3f) == 0 && ((1usize << (_la - 160)) & 4227858431) != 0) || ((((_la - 192)) & !0x3f) == 0 && ((1usize << (_la - 192)) & 1879048191) != 0) || ((((_la - 224)) & !0x3f) == 0 && ((1usize << (_la - 224)) & 4292747263) != 0) || ((((_la - 256)) & !0x3f) == 0 && ((1usize << (_la - 256)) & 100663159) != 0)) } {
				recog.err_handler.recover_inline(&mut recog.base)?;

			}
			else {
				if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
				recog.err_handler.report_match(&mut recog.base);
				recog.base.consume(&mut recog.err_handler);
			}
			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule()?;

		Ok(_localctx)
	}
}
	lazy_static!{
    static ref _ATN: Arc<ATN> =
        Arc::new(ATNDeserializer::new(None).deserialize(&mut _serializedATN.iter()));
    static ref _decision_to_DFA: Arc<Vec<antlr4rust::RwLock<DFA>>> = {
        let mut dfa = Vec::new();
        let size = _ATN.decision_to_state.len() as i32;
        for i in 0..size {
            dfa.push(DFA::new(
                _ATN.clone(),
                _ATN.get_decision_state(i),
                i,
            ).into())
        }
        Arc::new(dfa)
    };
	static ref _serializedATN: Vec<i32> = vec![
		4, 1, 292, 678, 2, 0, 7, 0, 2, 1, 7, 1, 2, 2, 7, 2, 2, 3, 7, 3, 2, 4, 
		7, 4, 2, 5, 7, 5, 2, 6, 7, 6, 2, 7, 7, 7, 2, 8, 7, 8, 2, 9, 7, 9, 2, 10, 
		7, 10, 2, 11, 7, 11, 2, 12, 7, 12, 2, 13, 7, 13, 2, 14, 7, 14, 2, 15, 
		7, 15, 2, 16, 7, 16, 2, 17, 7, 17, 2, 18, 7, 18, 2, 19, 7, 19, 2, 20, 
		7, 20, 2, 21, 7, 21, 2, 22, 7, 22, 2, 23, 7, 23, 2, 24, 7, 24, 2, 25, 
		7, 25, 2, 26, 7, 26, 2, 27, 7, 27, 2, 28, 7, 28, 2, 29, 7, 29, 1, 0, 1, 
		0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 5, 0, 73, 
		8, 0, 10, 0, 12, 0, 76, 9, 0, 1, 0, 1, 0, 1, 1, 1, 1, 3, 1, 82, 8, 1, 
		1, 1, 1, 1, 4, 1, 86, 8, 1, 11, 1, 12, 1, 87, 1, 2, 1, 2, 1, 2, 1, 2, 
		3, 2, 94, 8, 2, 1, 2, 5, 2, 97, 8, 2, 10, 2, 12, 2, 100, 9, 2, 1, 2, 1, 
		2, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 
		3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 3, 3, 124, 8, 3, 1, 
		3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 
		3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 3, 3, 149, 
		8, 3, 1, 3, 3, 3, 152, 8, 3, 1, 3, 3, 3, 155, 8, 3, 1, 3, 3, 3, 158, 8, 
		3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 
		3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 3, 3, 178, 8, 3, 1, 3, 1, 3, 1, 
		3, 1, 3, 1, 3, 1, 3, 3, 3, 186, 8, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 
		3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 
		3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 
		3, 3, 3, 218, 8, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 3, 3, 226, 8, 
		3, 1, 3, 1, 3, 1, 3, 1, 3, 3, 3, 232, 8, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 
		3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 3, 3, 249, 
		8, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 
		1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 
		1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 
		1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 
		1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 
		1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 
		3, 3, 322, 8, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 
		1, 3, 1, 3, 1, 3, 1, 3, 3, 3, 337, 8, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 
		1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 
		1, 3, 1, 3, 1, 3, 3, 3, 359, 8, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 
		1, 3, 1, 3, 3, 3, 369, 8, 3, 1, 3, 1, 3, 1, 3, 1, 3, 3, 3, 375, 8, 3, 
		1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 
		1, 3, 1, 3, 3, 3, 391, 8, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 
		3, 3, 400, 8, 3, 1, 3, 3, 3, 403, 8, 3, 1, 3, 3, 3, 406, 8, 3, 1, 3, 3, 
		3, 409, 8, 3, 1, 3, 3, 3, 412, 8, 3, 1, 3, 3, 3, 415, 8, 3, 1, 3, 1, 3, 
		1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 
		1, 3, 1, 3, 1, 3, 1, 3, 3, 3, 435, 8, 3, 1, 3, 3, 3, 438, 8, 3, 1, 3, 
		1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 3, 3, 446, 8, 3, 1, 4, 1, 4, 1, 4, 1, 4, 
		1, 4, 3, 4, 453, 8, 4, 1, 5, 1, 5, 1, 5, 1, 5, 1, 5, 3, 5, 460, 8, 5, 
		1, 6, 1, 6, 1, 6, 1, 6, 1, 6, 3, 6, 467, 8, 6, 1, 7, 1, 7, 1, 7, 5, 7, 
		472, 8, 7, 10, 7, 12, 7, 475, 9, 7, 1, 7, 1, 7, 1, 7, 1, 7, 3, 7, 481, 
		8, 7, 5, 7, 483, 8, 7, 10, 7, 12, 7, 486, 9, 7, 1, 7, 5, 7, 489, 8, 7, 
		10, 7, 12, 7, 492, 9, 7, 1, 7, 1, 7, 1, 8, 1, 8, 1, 8, 3, 8, 499, 8, 8, 
		1, 8, 1, 8, 3, 8, 503, 8, 8, 1, 9, 1, 9, 3, 9, 507, 8, 9, 1, 10, 1, 10, 
		5, 10, 511, 8, 10, 10, 10, 12, 10, 514, 9, 10, 1, 10, 1, 10, 4, 10, 518, 
		8, 10, 11, 10, 12, 10, 519, 1, 10, 5, 10, 523, 8, 10, 10, 10, 12, 10, 
		526, 9, 10, 1, 11, 1, 11, 1, 11, 5, 11, 531, 8, 11, 10, 11, 12, 11, 534, 
		9, 11, 1, 11, 3, 11, 537, 8, 11, 1, 12, 1, 12, 5, 12, 541, 8, 12, 10, 
		12, 12, 12, 544, 9, 12, 1, 12, 4, 12, 547, 8, 12, 11, 12, 12, 12, 548, 
		1, 12, 1, 12, 1, 13, 1, 13, 1, 13, 1, 13, 1, 14, 1, 14, 5, 14, 559, 8, 
		14, 10, 14, 12, 14, 562, 9, 14, 1, 14, 1, 14, 5, 14, 566, 8, 14, 10, 14, 
		12, 14, 569, 9, 14, 1, 14, 1, 14, 5, 14, 573, 8, 14, 10, 14, 12, 14, 576, 
		9, 14, 1, 14, 3, 14, 579, 8, 14, 1, 14, 5, 14, 582, 8, 14, 10, 14, 12, 
		14, 585, 9, 14, 1, 14, 3, 14, 588, 8, 14, 1, 15, 1, 15, 5, 15, 592, 8, 
		15, 10, 15, 12, 15, 595, 9, 15, 1, 15, 1, 15, 3, 15, 599, 8, 15, 1, 16, 
		1, 16, 5, 16, 603, 8, 16, 10, 16, 12, 16, 606, 9, 16, 1, 16, 1, 16, 3, 
		16, 610, 8, 16, 1, 17, 1, 17, 1, 17, 1, 17, 3, 17, 616, 8, 17, 1, 18, 
		1, 18, 1, 18, 1, 18, 3, 18, 622, 8, 18, 1, 19, 1, 19, 3, 19, 626, 8, 19, 
		1, 20, 1, 20, 3, 20, 630, 8, 20, 1, 21, 1, 21, 1, 21, 3, 21, 635, 8, 21, 
		1, 22, 1, 22, 3, 22, 639, 8, 22, 1, 22, 1, 22, 1, 23, 1, 23, 4, 23, 645, 
		8, 23, 11, 23, 12, 23, 646, 1, 24, 1, 24, 1, 24, 1, 24, 4, 24, 653, 8, 
		24, 11, 24, 12, 24, 654, 1, 25, 1, 25, 1, 25, 1, 25, 1, 25, 1, 25, 1, 
		25, 4, 25, 664, 8, 25, 11, 25, 12, 25, 665, 1, 26, 1, 26, 3, 26, 670, 
		8, 26, 1, 27, 1, 27, 1, 28, 1, 28, 1, 29, 1, 29, 1, 29, 0, 0, 30, 0, 2, 
		4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30, 32, 34, 36, 38, 40, 
		42, 44, 46, 48, 50, 52, 54, 56, 58, 0, 83, 2, 0, 16, 16, 216, 216, 1, 
		0, 7, 8, 4, 0, 23, 23, 59, 59, 268, 268, 270, 270, 1, 0, 13, 14, 2, 0, 
		22, 22, 26, 26, 2, 0, 24, 24, 268, 268, 1, 0, 30, 31, 2, 0, 33, 33, 41, 
		41, 2, 0, 62, 62, 139, 139, 2, 0, 184, 184, 253, 253, 2, 0, 37, 37, 269, 
		269, 2, 0, 38, 38, 42, 42, 1, 0, 43, 44, 1, 0, 45, 46, 1, 0, 57, 58, 2, 
		0, 60, 60, 64, 64, 2, 0, 62, 62, 271, 271, 3, 0, 270, 270, 273, 273, 277, 
		279, 1, 0, 272, 274, 6, 0, 35, 35, 101, 101, 241, 241, 269, 269, 275, 
		275, 277, 277, 2, 0, 4, 4, 80, 80, 1, 0, 74, 75, 4, 0, 29, 29, 50, 51, 
		71, 73, 255, 255, 2, 0, 76, 76, 82, 82, 1, 0, 93, 94, 4, 0, 24, 24, 108, 
		108, 112, 112, 268, 268, 2, 0, 3, 3, 105, 105, 3, 0, 29, 29, 50, 50, 73, 
		73, 2, 0, 108, 108, 112, 112, 3, 0, 270, 270, 277, 277, 279, 279, 1, 0, 
		114, 115, 2, 0, 117, 117, 126, 126, 2, 0, 116, 116, 121, 121, 1, 0, 124, 
		125, 2, 0, 122, 122, 127, 127, 1, 0, 128, 129, 1, 0, 134, 135, 2, 0, 137, 
		137, 142, 142, 2, 0, 136, 136, 139, 139, 1, 0, 150, 151, 1, 0, 153, 154, 
		1, 0, 155, 156, 1, 0, 157, 158, 1, 0, 160, 161, 2, 0, 170, 170, 179, 179, 
		2, 0, 167, 167, 171, 171, 1, 0, 174, 175, 1, 0, 176, 177, 1, 0, 180, 181, 
		1, 0, 186, 187, 2, 0, 191, 191, 193, 193, 2, 0, 34, 34, 98, 99, 1, 0, 
		188, 189, 1, 0, 194, 195, 3, 0, 95, 95, 164, 164, 212, 212, 1, 0, 197, 
		198, 1, 0, 200, 201, 2, 0, 206, 206, 208, 208, 2, 0, 65, 65, 244, 244, 
		1, 0, 210, 211, 1, 0, 214, 215, 8, 0, 19, 19, 23, 23, 85, 87, 89, 89, 
		96, 96, 256, 256, 274, 274, 278, 278, 2, 0, 218, 218, 276, 276, 1, 0, 
		226, 227, 2, 0, 229, 229, 247, 247, 2, 0, 230, 230, 277, 277, 1, 0, 235, 
		236, 1, 0, 242, 243, 1, 0, 248, 249, 2, 0, 68, 68, 144, 144, 2, 0, 168, 
		169, 224, 225, 2, 0, 49, 49, 131, 131, 3, 0, 11, 11, 206, 206, 244, 244, 
		1, 0, 258, 259, 2, 0, 260, 260, 263, 263, 4, 0, 23, 23, 261, 261, 268, 
		268, 280, 280, 2, 0, 264, 264, 280, 280, 2, 0, 65, 65, 228, 228, 1, 0, 
		265, 266, 2, 0, 69, 69, 199, 199, 1, 0, 238, 240, 1, 0, 285, 286, 16, 
		0, 1, 17, 19, 24, 26, 51, 53, 54, 56, 60, 62, 76, 78, 87, 89, 185, 187, 
		219, 221, 222, 224, 236, 241, 244, 246, 258, 260, 262, 264, 280, 282, 
		282, 891, 0, 74, 1, 0, 0, 0, 2, 79, 1, 0, 0, 0, 4, 89, 1, 0, 0, 0, 6, 
		445, 1, 0, 0, 0, 8, 447, 1, 0, 0, 0, 10, 454, 1, 0, 0, 0, 12, 461, 1, 
		0, 0, 0, 14, 468, 1, 0, 0, 0, 16, 498, 1, 0, 0, 0, 18, 506, 1, 0, 0, 0, 
		20, 508, 1, 0, 0, 0, 22, 527, 1, 0, 0, 0, 24, 538, 1, 0, 0, 0, 26, 552, 
		1, 0, 0, 0, 28, 556, 1, 0, 0, 0, 30, 589, 1, 0, 0, 0, 32, 600, 1, 0, 0, 
		0, 34, 615, 1, 0, 0, 0, 36, 621, 1, 0, 0, 0, 38, 623, 1, 0, 0, 0, 40, 
		627, 1, 0, 0, 0, 42, 631, 1, 0, 0, 0, 44, 636, 1, 0, 0, 0, 46, 644, 1, 
		0, 0, 0, 48, 652, 1, 0, 0, 0, 50, 663, 1, 0, 0, 0, 52, 669, 1, 0, 0, 0, 
		54, 671, 1, 0, 0, 0, 56, 673, 1, 0, 0, 0, 58, 675, 1, 0, 0, 0, 60, 73, 
		3, 2, 1, 0, 61, 73, 3, 14, 7, 0, 62, 73, 3, 8, 4, 0, 63, 73, 3, 10, 5, 
		0, 64, 73, 3, 12, 6, 0, 65, 73, 3, 26, 13, 0, 66, 73, 3, 22, 11, 0, 67, 
		73, 3, 38, 19, 0, 68, 73, 3, 40, 20, 0, 69, 73, 3, 42, 21, 0, 70, 73, 
		3, 50, 25, 0, 71, 73, 5, 289, 0, 0, 72, 60, 1, 0, 0, 0, 72, 61, 1, 0, 
		0, 0, 72, 62, 1, 0, 0, 0, 72, 63, 1, 0, 0, 0, 72, 64, 1, 0, 0, 0, 72, 
		65, 1, 0, 0, 0, 72, 66, 1, 0, 0, 0, 72, 67, 1, 0, 0, 0, 72, 68, 1, 0, 
		0, 0, 72, 69, 1, 0, 0, 0, 72, 70, 1, 0, 0, 0, 72, 71, 1, 0, 0, 0, 73, 
		76, 1, 0, 0, 0, 74, 72, 1, 0, 0, 0, 74, 75, 1, 0, 0, 0, 75, 77, 1, 0, 
		0, 0, 76, 74, 1, 0, 0, 0, 77, 78, 5, 0, 0, 1, 78, 1, 1, 0, 0, 0, 79, 85, 
		7, 0, 0, 0, 80, 82, 5, 282, 0, 0, 81, 80, 1, 0, 0, 0, 81, 82, 1, 0, 0, 
		0, 82, 83, 1, 0, 0, 0, 83, 86, 3, 6, 3, 0, 84, 86, 3, 4, 2, 0, 85, 81, 
		1, 0, 0, 0, 85, 84, 1, 0, 0, 0, 86, 87, 1, 0, 0, 0, 87, 85, 1, 0, 0, 0, 
		87, 88, 1, 0, 0, 0, 88, 3, 1, 0, 0, 0, 89, 90, 5, 262, 0, 0, 90, 91, 5, 
		88, 0, 0, 91, 98, 3, 6, 3, 0, 92, 94, 5, 282, 0, 0, 93, 92, 1, 0, 0, 0, 
		93, 94, 1, 0, 0, 0, 94, 95, 1, 0, 0, 0, 95, 97, 3, 6, 3, 0, 96, 93, 1, 
		0, 0, 0, 97, 100, 1, 0, 0, 0, 98, 96, 1, 0, 0, 0, 98, 99, 1, 0, 0, 0, 
		99, 101, 1, 0, 0, 0, 100, 98, 1, 0, 0, 0, 101, 102, 5, 223, 0, 0, 102, 
		5, 1, 0, 0, 0, 103, 446, 5, 1, 0, 0, 104, 446, 5, 2, 0, 0, 105, 446, 5, 
		6, 0, 0, 106, 107, 7, 1, 0, 0, 107, 108, 5, 88, 0, 0, 108, 109, 7, 2, 
		0, 0, 109, 446, 5, 223, 0, 0, 110, 446, 5, 10, 0, 0, 111, 446, 5, 12, 
		0, 0, 112, 113, 7, 3, 0, 0, 113, 114, 5, 88, 0, 0, 114, 115, 3, 54, 27, 
		0, 115, 116, 5, 223, 0, 0, 116, 446, 1, 0, 0, 0, 117, 446, 5, 17, 0, 0, 
		118, 123, 5, 18, 0, 0, 119, 120, 5, 88, 0, 0, 120, 121, 3, 54, 27, 0, 
		121, 122, 5, 223, 0, 0, 122, 124, 1, 0, 0, 0, 123, 119, 1, 0, 0, 0, 123, 
		124, 1, 0, 0, 0, 124, 446, 1, 0, 0, 0, 125, 446, 5, 20, 0, 0, 126, 446, 
		5, 21, 0, 0, 127, 128, 7, 4, 0, 0, 128, 129, 5, 88, 0, 0, 129, 130, 3, 
		54, 27, 0, 130, 131, 5, 223, 0, 0, 131, 446, 1, 0, 0, 0, 132, 446, 7, 
		5, 0, 0, 133, 446, 5, 27, 0, 0, 134, 446, 5, 28, 0, 0, 135, 136, 7, 6, 
		0, 0, 136, 137, 5, 88, 0, 0, 137, 138, 3, 54, 27, 0, 138, 139, 5, 223, 
		0, 0, 139, 446, 1, 0, 0, 0, 140, 141, 5, 32, 0, 0, 141, 142, 5, 88, 0, 
		0, 142, 143, 3, 54, 27, 0, 143, 144, 5, 223, 0, 0, 144, 446, 1, 0, 0, 
		0, 145, 157, 7, 7, 0, 0, 146, 148, 5, 88, 0, 0, 147, 149, 7, 8, 0, 0, 
		148, 147, 1, 0, 0, 0, 148, 149, 1, 0, 0, 0, 149, 151, 1, 0, 0, 0, 150, 
		152, 5, 282, 0, 0, 151, 150, 1, 0, 0, 0, 151, 152, 1, 0, 0, 0, 152, 154, 
		1, 0, 0, 0, 153, 155, 7, 9, 0, 0, 154, 153, 1, 0, 0, 0, 154, 155, 1, 0, 
		0, 0, 155, 156, 1, 0, 0, 0, 156, 158, 5, 223, 0, 0, 157, 146, 1, 0, 0, 
		0, 157, 158, 1, 0, 0, 0, 158, 446, 1, 0, 0, 0, 159, 446, 5, 34, 0, 0, 
		160, 446, 7, 10, 0, 0, 161, 446, 5, 36, 0, 0, 162, 446, 7, 11, 0, 0, 163, 
		446, 5, 40, 0, 0, 164, 446, 7, 12, 0, 0, 165, 446, 7, 13, 0, 0, 166, 446, 
		5, 47, 0, 0, 167, 446, 5, 53, 0, 0, 168, 446, 5, 56, 0, 0, 169, 446, 7, 
		14, 0, 0, 170, 446, 7, 15, 0, 0, 171, 446, 5, 61, 0, 0, 172, 173, 7, 16, 
		0, 0, 173, 174, 5, 88, 0, 0, 174, 177, 7, 17, 0, 0, 175, 176, 5, 282, 
		0, 0, 176, 178, 7, 17, 0, 0, 177, 175, 1, 0, 0, 0, 177, 178, 1, 0, 0, 
		0, 178, 179, 1, 0, 0, 0, 179, 446, 5, 223, 0, 0, 180, 181, 5, 63, 0, 0, 
		181, 182, 5, 88, 0, 0, 182, 185, 7, 18, 0, 0, 183, 184, 5, 282, 0, 0, 
		184, 186, 7, 19, 0, 0, 185, 183, 1, 0, 0, 0, 185, 186, 1, 0, 0, 0, 186, 
		187, 1, 0, 0, 0, 187, 446, 5, 223, 0, 0, 188, 446, 5, 66, 0, 0, 189, 446, 
		5, 67, 0, 0, 190, 191, 5, 70, 0, 0, 191, 192, 5, 88, 0, 0, 192, 193, 7, 
		20, 0, 0, 193, 446, 5, 223, 0, 0, 194, 195, 7, 21, 0, 0, 195, 196, 5, 
		88, 0, 0, 196, 197, 7, 22, 0, 0, 197, 446, 5, 223, 0, 0, 198, 446, 5, 
		77, 0, 0, 199, 446, 5, 78, 0, 0, 200, 446, 5, 79, 0, 0, 201, 446, 5, 81, 
		0, 0, 202, 203, 7, 23, 0, 0, 203, 204, 5, 88, 0, 0, 204, 205, 3, 54, 27, 
		0, 205, 206, 5, 223, 0, 0, 206, 446, 1, 0, 0, 0, 207, 446, 5, 83, 0, 0, 
		208, 446, 5, 84, 0, 0, 209, 446, 5, 90, 0, 0, 210, 211, 5, 91, 0, 0, 211, 
		212, 5, 88, 0, 0, 212, 213, 3, 54, 27, 0, 213, 214, 5, 282, 0, 0, 214, 
		217, 3, 54, 27, 0, 215, 216, 5, 282, 0, 0, 216, 218, 3, 54, 27, 0, 217, 
		215, 1, 0, 0, 0, 217, 218, 1, 0, 0, 0, 218, 219, 1, 0, 0, 0, 219, 220, 
		5, 223, 0, 0, 220, 446, 1, 0, 0, 0, 221, 225, 7, 24, 0, 0, 222, 223, 5, 
		88, 0, 0, 223, 224, 7, 25, 0, 0, 224, 226, 5, 223, 0, 0, 225, 222, 1, 
		0, 0, 0, 225, 226, 1, 0, 0, 0, 226, 446, 1, 0, 0, 0, 227, 231, 5, 97, 
		0, 0, 228, 229, 5, 88, 0, 0, 229, 230, 7, 26, 0, 0, 230, 232, 5, 223, 
		0, 0, 231, 228, 1, 0, 0, 0, 231, 232, 1, 0, 0, 0, 232, 446, 1, 0, 0, 0, 
		233, 234, 5, 100, 0, 0, 234, 235, 5, 88, 0, 0, 235, 236, 7, 27, 0, 0, 
		236, 446, 5, 223, 0, 0, 237, 446, 5, 103, 0, 0, 238, 446, 5, 104, 0, 0, 
		239, 446, 5, 106, 0, 0, 240, 446, 5, 107, 0, 0, 241, 446, 5, 109, 0, 0, 
		242, 446, 5, 110, 0, 0, 243, 446, 5, 111, 0, 0, 244, 248, 7, 28, 0, 0, 
		245, 246, 5, 88, 0, 0, 246, 247, 7, 29, 0, 0, 247, 249, 5, 223, 0, 0, 
		248, 245, 1, 0, 0, 0, 248, 249, 1, 0, 0, 0, 249, 446, 1, 0, 0, 0, 250, 
		446, 5, 113, 0, 0, 251, 446, 7, 30, 0, 0, 252, 446, 7, 31, 0, 0, 253, 
		446, 5, 118, 0, 0, 254, 446, 5, 120, 0, 0, 255, 446, 7, 32, 0, 0, 256, 
		446, 5, 123, 0, 0, 257, 446, 5, 119, 0, 0, 258, 446, 7, 33, 0, 0, 259, 
		446, 7, 34, 0, 0, 260, 446, 7, 35, 0, 0, 261, 446, 5, 130, 0, 0, 262, 
		446, 5, 132, 0, 0, 263, 446, 5, 133, 0, 0, 264, 446, 7, 36, 0, 0, 265, 
		446, 7, 37, 0, 0, 266, 446, 5, 138, 0, 0, 267, 446, 7, 38, 0, 0, 268, 
		446, 5, 140, 0, 0, 269, 446, 5, 141, 0, 0, 270, 446, 5, 143, 0, 0, 271, 
		446, 5, 145, 0, 0, 272, 446, 5, 146, 0, 0, 273, 446, 5, 147, 0, 0, 274, 
		446, 5, 148, 0, 0, 275, 446, 5, 149, 0, 0, 276, 446, 7, 39, 0, 0, 277, 
		446, 5, 152, 0, 0, 278, 446, 7, 40, 0, 0, 279, 446, 7, 41, 0, 0, 280, 
		446, 7, 42, 0, 0, 281, 446, 5, 159, 0, 0, 282, 446, 7, 43, 0, 0, 283, 
		446, 5, 162, 0, 0, 284, 446, 5, 163, 0, 0, 285, 446, 5, 165, 0, 0, 286, 
		446, 5, 166, 0, 0, 287, 446, 7, 44, 0, 0, 288, 446, 7, 45, 0, 0, 289, 
		446, 5, 172, 0, 0, 290, 446, 5, 173, 0, 0, 291, 446, 7, 46, 0, 0, 292, 
		446, 7, 47, 0, 0, 293, 446, 5, 178, 0, 0, 294, 446, 7, 48, 0, 0, 295, 
		446, 5, 182, 0, 0, 296, 446, 5, 183, 0, 0, 297, 446, 5, 185, 0, 0, 298, 
		446, 7, 49, 0, 0, 299, 446, 5, 192, 0, 0, 300, 301, 7, 50, 0, 0, 301, 
		302, 5, 88, 0, 0, 302, 303, 7, 51, 0, 0, 303, 446, 5, 223, 0, 0, 304, 
		446, 5, 185, 0, 0, 305, 446, 7, 52, 0, 0, 306, 446, 5, 190, 0, 0, 307, 
		446, 7, 53, 0, 0, 308, 309, 5, 196, 0, 0, 309, 310, 5, 88, 0, 0, 310, 
		311, 7, 54, 0, 0, 311, 446, 5, 223, 0, 0, 312, 446, 7, 55, 0, 0, 313, 
		446, 7, 56, 0, 0, 314, 315, 5, 204, 0, 0, 315, 316, 5, 88, 0, 0, 316, 
		317, 3, 54, 27, 0, 317, 318, 5, 282, 0, 0, 318, 321, 3, 54, 27, 0, 319, 
		320, 5, 282, 0, 0, 320, 322, 3, 54, 27, 0, 321, 319, 1, 0, 0, 0, 321, 
		322, 1, 0, 0, 0, 322, 323, 1, 0, 0, 0, 323, 324, 5, 223, 0, 0, 324, 446, 
		1, 0, 0, 0, 325, 326, 5, 205, 0, 0, 326, 327, 5, 88, 0, 0, 327, 328, 3, 
		54, 27, 0, 328, 329, 5, 282, 0, 0, 329, 330, 3, 54, 27, 0, 330, 331, 5, 
		223, 0, 0, 331, 446, 1, 0, 0, 0, 332, 336, 7, 57, 0, 0, 333, 334, 5, 88, 
		0, 0, 334, 335, 7, 58, 0, 0, 335, 337, 5, 223, 0, 0, 336, 333, 1, 0, 0, 
		0, 336, 337, 1, 0, 0, 0, 337, 446, 1, 0, 0, 0, 338, 446, 5, 207, 0, 0, 
		339, 446, 5, 209, 0, 0, 340, 446, 5, 203, 0, 0, 341, 342, 7, 59, 0, 0, 
		342, 343, 5, 88, 0, 0, 343, 344, 3, 52, 26, 0, 344, 345, 5, 223, 0, 0, 
		345, 446, 1, 0, 0, 0, 346, 347, 7, 60, 0, 0, 347, 348, 5, 88, 0, 0, 348, 
		349, 7, 61, 0, 0, 349, 446, 5, 223, 0, 0, 350, 446, 5, 217, 0, 0, 351, 
		446, 7, 62, 0, 0, 352, 446, 5, 219, 0, 0, 353, 354, 5, 222, 0, 0, 354, 
		358, 5, 88, 0, 0, 355, 359, 5, 5, 0, 0, 356, 359, 5, 9, 0, 0, 357, 359, 
		3, 54, 27, 0, 358, 355, 1, 0, 0, 0, 358, 356, 1, 0, 0, 0, 358, 357, 1, 
		0, 0, 0, 359, 360, 1, 0, 0, 0, 360, 446, 5, 223, 0, 0, 361, 368, 7, 63, 
		0, 0, 362, 363, 5, 88, 0, 0, 363, 364, 3, 54, 27, 0, 364, 365, 5, 282, 
		0, 0, 365, 366, 3, 54, 27, 0, 366, 367, 5, 223, 0, 0, 367, 369, 1, 0, 
		0, 0, 368, 362, 1, 0, 0, 0, 368, 369, 1, 0, 0, 0, 369, 446, 1, 0, 0, 0, 
		370, 371, 7, 64, 0, 0, 371, 374, 5, 88, 0, 0, 372, 375, 5, 92, 0, 0, 373, 
		375, 3, 54, 27, 0, 374, 372, 1, 0, 0, 0, 374, 373, 1, 0, 0, 0, 375, 376, 
		1, 0, 0, 0, 376, 446, 5, 223, 0, 0, 377, 446, 7, 65, 0, 0, 378, 446, 5, 
		231, 0, 0, 379, 380, 5, 232, 0, 0, 380, 381, 5, 88, 0, 0, 381, 382, 3, 
		54, 27, 0, 382, 383, 5, 223, 0, 0, 383, 446, 1, 0, 0, 0, 384, 446, 5, 
		233, 0, 0, 385, 390, 5, 234, 0, 0, 386, 387, 5, 88, 0, 0, 387, 388, 3, 
		54, 27, 0, 388, 389, 5, 223, 0, 0, 389, 391, 1, 0, 0, 0, 390, 386, 1, 
		0, 0, 0, 390, 391, 1, 0, 0, 0, 391, 446, 1, 0, 0, 0, 392, 446, 7, 66, 
		0, 0, 393, 446, 7, 67, 0, 0, 394, 446, 5, 246, 0, 0, 395, 446, 7, 68, 
		0, 0, 396, 414, 5, 250, 0, 0, 397, 399, 5, 88, 0, 0, 398, 400, 7, 69, 
		0, 0, 399, 398, 1, 0, 0, 0, 399, 400, 1, 0, 0, 0, 400, 402, 1, 0, 0, 0, 
		401, 403, 5, 282, 0, 0, 402, 401, 1, 0, 0, 0, 402, 403, 1, 0, 0, 0, 403, 
		405, 1, 0, 0, 0, 404, 406, 7, 70, 0, 0, 405, 404, 1, 0, 0, 0, 405, 406, 
		1, 0, 0, 0, 406, 408, 1, 0, 0, 0, 407, 409, 5, 282, 0, 0, 408, 407, 1, 
		0, 0, 0, 408, 409, 1, 0, 0, 0, 409, 411, 1, 0, 0, 0, 410, 412, 7, 71, 
		0, 0, 411, 410, 1, 0, 0, 0, 411, 412, 1, 0, 0, 0, 412, 413, 1, 0, 0, 0, 
		413, 415, 5, 223, 0, 0, 414, 397, 1, 0, 0, 0, 414, 415, 1, 0, 0, 0, 415, 
		446, 1, 0, 0, 0, 416, 446, 5, 251, 0, 0, 417, 418, 5, 254, 0, 0, 418, 
		419, 5, 88, 0, 0, 419, 420, 7, 72, 0, 0, 420, 446, 5, 223, 0, 0, 421, 
		446, 5, 257, 0, 0, 422, 423, 7, 73, 0, 0, 423, 424, 5, 88, 0, 0, 424, 
		425, 3, 52, 26, 0, 425, 426, 5, 223, 0, 0, 426, 446, 1, 0, 0, 0, 427, 
		428, 7, 74, 0, 0, 428, 429, 5, 88, 0, 0, 429, 430, 7, 75, 0, 0, 430, 446, 
		5, 223, 0, 0, 431, 437, 7, 76, 0, 0, 432, 434, 5, 88, 0, 0, 433, 435, 
		7, 77, 0, 0, 434, 433, 1, 0, 0, 0, 434, 435, 1, 0, 0, 0, 435, 436, 1, 
		0, 0, 0, 436, 438, 5, 223, 0, 0, 437, 432, 1, 0, 0, 0, 437, 438, 1, 0, 
		0, 0, 438, 446, 1, 0, 0, 0, 439, 440, 7, 78, 0, 0, 440, 441, 5, 88, 0, 
		0, 441, 442, 3, 54, 27, 0, 442, 443, 5, 223, 0, 0, 443, 446, 1, 0, 0, 
		0, 444, 446, 5, 267, 0, 0, 445, 103, 1, 0, 0, 0, 445, 104, 1, 0, 0, 0, 
		445, 105, 1, 0, 0, 0, 445, 106, 1, 0, 0, 0, 445, 110, 1, 0, 0, 0, 445, 
		111, 1, 0, 0, 0, 445, 112, 1, 0, 0, 0, 445, 117, 1, 0, 0, 0, 445, 118, 
		1, 0, 0, 0, 445, 125, 1, 0, 0, 0, 445, 126, 1, 0, 0, 0, 445, 127, 1, 0, 
		0, 0, 445, 132, 1, 0, 0, 0, 445, 133, 1, 0, 0, 0, 445, 134, 1, 0, 0, 0, 
		445, 135, 1, 0, 0, 0, 445, 140, 1, 0, 0, 0, 445, 145, 1, 0, 0, 0, 445, 
		159, 1, 0, 0, 0, 445, 160, 1, 0, 0, 0, 445, 161, 1, 0, 0, 0, 445, 162, 
		1, 0, 0, 0, 445, 163, 1, 0, 0, 0, 445, 164, 1, 0, 0, 0, 445, 165, 1, 0, 
		0, 0, 445, 166, 1, 0, 0, 0, 445, 167, 1, 0, 0, 0, 445, 168, 1, 0, 0, 0, 
		445, 169, 1, 0, 0, 0, 445, 170, 1, 0, 0, 0, 445, 171, 1, 0, 0, 0, 445, 
		172, 1, 0, 0, 0, 445, 180, 1, 0, 0, 0, 445, 188, 1, 0, 0, 0, 445, 189, 
		1, 0, 0, 0, 445, 190, 1, 0, 0, 0, 445, 194, 1, 0, 0, 0, 445, 198, 1, 0, 
		0, 0, 445, 199, 1, 0, 0, 0, 445, 200, 1, 0, 0, 0, 445, 201, 1, 0, 0, 0, 
		445, 202, 1, 0, 0, 0, 445, 207, 1, 0, 0, 0, 445, 208, 1, 0, 0, 0, 445, 
		209, 1, 0, 0, 0, 445, 210, 1, 0, 0, 0, 445, 221, 1, 0, 0, 0, 445, 227, 
		1, 0, 0, 0, 445, 233, 1, 0, 0, 0, 445, 237, 1, 0, 0, 0, 445, 238, 1, 0, 
		0, 0, 445, 239, 1, 0, 0, 0, 445, 240, 1, 0, 0, 0, 445, 241, 1, 0, 0, 0, 
		445, 242, 1, 0, 0, 0, 445, 243, 1, 0, 0, 0, 445, 244, 1, 0, 0, 0, 445, 
		250, 1, 0, 0, 0, 445, 251, 1, 0, 0, 0, 445, 252, 1, 0, 0, 0, 445, 253, 
		1, 0, 0, 0, 445, 254, 1, 0, 0, 0, 445, 255, 1, 0, 0, 0, 445, 256, 1, 0, 
		0, 0, 445, 257, 1, 0, 0, 0, 445, 258, 1, 0, 0, 0, 445, 259, 1, 0, 0, 0, 
		445, 260, 1, 0, 0, 0, 445, 261, 1, 0, 0, 0, 445, 262, 1, 0, 0, 0, 445, 
		263, 1, 0, 0, 0, 445, 264, 1, 0, 0, 0, 445, 265, 1, 0, 0, 0, 445, 266, 
		1, 0, 0, 0, 445, 267, 1, 0, 0, 0, 445, 268, 1, 0, 0, 0, 445, 269, 1, 0, 
		0, 0, 445, 270, 1, 0, 0, 0, 445, 271, 1, 0, 0, 0, 445, 272, 1, 0, 0, 0, 
		445, 273, 1, 0, 0, 0, 445, 274, 1, 0, 0, 0, 445, 275, 1, 0, 0, 0, 445, 
		276, 1, 0, 0, 0, 445, 277, 1, 0, 0, 0, 445, 278, 1, 0, 0, 0, 445, 279, 
		1, 0, 0, 0, 445, 280, 1, 0, 0, 0, 445, 281, 1, 0, 0, 0, 445, 282, 1, 0, 
		0, 0, 445, 283, 1, 0, 0, 0, 445, 284, 1, 0, 0, 0, 445, 285, 1, 0, 0, 0, 
		445, 286, 1, 0, 0, 0, 445, 287, 1, 0, 0, 0, 445, 288, 1, 0, 0, 0, 445, 
		289, 1, 0, 0, 0, 445, 290, 1, 0, 0, 0, 445, 291, 1, 0, 0, 0, 445, 292, 
		1, 0, 0, 0, 445, 293, 1, 0, 0, 0, 445, 294, 1, 0, 0, 0, 445, 295, 1, 0, 
		0, 0, 445, 296, 1, 0, 0, 0, 445, 297, 1, 0, 0, 0, 445, 298, 1, 0, 0, 0, 
		445, 299, 1, 0, 0, 0, 445, 300, 1, 0, 0, 0, 445, 304, 1, 0, 0, 0, 445, 
		305, 1, 0, 0, 0, 445, 306, 1, 0, 0, 0, 445, 307, 1, 0, 0, 0, 445, 308, 
		1, 0, 0, 0, 445, 312, 1, 0, 0, 0, 445, 313, 1, 0, 0, 0, 445, 314, 1, 0, 
		0, 0, 445, 325, 1, 0, 0, 0, 445, 332, 1, 0, 0, 0, 445, 338, 1, 0, 0, 0, 
		445, 339, 1, 0, 0, 0, 445, 340, 1, 0, 0, 0, 445, 341, 1, 0, 0, 0, 445, 
		346, 1, 0, 0, 0, 445, 350, 1, 0, 0, 0, 445, 351, 1, 0, 0, 0, 445, 352, 
		1, 0, 0, 0, 445, 353, 1, 0, 0, 0, 445, 361, 1, 0, 0, 0, 445, 370, 1, 0, 
		0, 0, 445, 377, 1, 0, 0, 0, 445, 378, 1, 0, 0, 0, 445, 379, 1, 0, 0, 0, 
		445, 384, 1, 0, 0, 0, 445, 385, 1, 0, 0, 0, 445, 392, 1, 0, 0, 0, 445, 
		393, 1, 0, 0, 0, 445, 394, 1, 0, 0, 0, 445, 395, 1, 0, 0, 0, 445, 396, 
		1, 0, 0, 0, 445, 416, 1, 0, 0, 0, 445, 417, 1, 0, 0, 0, 445, 421, 1, 0, 
		0, 0, 445, 422, 1, 0, 0, 0, 445, 427, 1, 0, 0, 0, 445, 431, 1, 0, 0, 0, 
		445, 439, 1, 0, 0, 0, 445, 444, 1, 0, 0, 0, 446, 7, 1, 0, 0, 0, 447, 448, 
		5, 55, 0, 0, 448, 449, 5, 18, 0, 0, 449, 450, 3, 46, 23, 0, 450, 452, 
		5, 52, 0, 0, 451, 453, 5, 283, 0, 0, 452, 451, 1, 0, 0, 0, 452, 453, 1, 
		0, 0, 0, 453, 9, 1, 0, 0, 0, 454, 455, 5, 55, 0, 0, 455, 456, 5, 234, 
		0, 0, 456, 457, 3, 48, 24, 0, 457, 459, 5, 52, 0, 0, 458, 460, 5, 283, 
		0, 0, 459, 458, 1, 0, 0, 0, 459, 460, 1, 0, 0, 0, 460, 11, 1, 0, 0, 0, 
		461, 462, 5, 55, 0, 0, 462, 463, 5, 237, 0, 0, 463, 464, 3, 46, 23, 0, 
		464, 466, 5, 52, 0, 0, 465, 467, 5, 283, 0, 0, 466, 465, 1, 0, 0, 0, 466, 
		467, 1, 0, 0, 0, 467, 13, 1, 0, 0, 0, 468, 469, 5, 25, 0, 0, 469, 484, 
		3, 16, 8, 0, 470, 472, 5, 289, 0, 0, 471, 470, 1, 0, 0, 0, 472, 475, 1, 
		0, 0, 0, 473, 471, 1, 0, 0, 0, 473, 474, 1, 0, 0, 0, 474, 480, 1, 0, 0, 
		0, 475, 473, 1, 0, 0, 0, 476, 481, 3, 30, 15, 0, 477, 481, 3, 32, 16, 
		0, 478, 481, 3, 20, 10, 0, 479, 481, 5, 245, 0, 0, 480, 476, 1, 0, 0, 
		0, 480, 477, 1, 0, 0, 0, 480, 478, 1, 0, 0, 0, 480, 479, 1, 0, 0, 0, 481, 
		483, 1, 0, 0, 0, 482, 473, 1, 0, 0, 0, 483, 486, 1, 0, 0, 0, 484, 482, 
		1, 0, 0, 0, 484, 485, 1, 0, 0, 0, 485, 490, 1, 0, 0, 0, 486, 484, 1, 0, 
		0, 0, 487, 489, 5, 289, 0, 0, 488, 487, 1, 0, 0, 0, 489, 492, 1, 0, 0, 
		0, 490, 488, 1, 0, 0, 0, 490, 491, 1, 0, 0, 0, 491, 493, 1, 0, 0, 0, 492, 
		490, 1, 0, 0, 0, 493, 494, 5, 283, 0, 0, 494, 15, 1, 0, 0, 0, 495, 499, 
		3, 54, 27, 0, 496, 499, 3, 52, 26, 0, 497, 499, 3, 56, 28, 0, 498, 495, 
		1, 0, 0, 0, 498, 496, 1, 0, 0, 0, 498, 497, 1, 0, 0, 0, 499, 502, 1, 0, 
		0, 0, 500, 501, 7, 79, 0, 0, 501, 503, 3, 18, 9, 0, 502, 500, 1, 0, 0, 
		0, 502, 503, 1, 0, 0, 0, 503, 17, 1, 0, 0, 0, 504, 507, 3, 54, 27, 0, 
		505, 507, 3, 52, 26, 0, 506, 504, 1, 0, 0, 0, 506, 505, 1, 0, 0, 0, 507, 
		19, 1, 0, 0, 0, 508, 512, 5, 221, 0, 0, 509, 511, 5, 289, 0, 0, 510, 509, 
		1, 0, 0, 0, 511, 514, 1, 0, 0, 0, 512, 510, 1, 0, 0, 0, 512, 513, 1, 0, 
		0, 0, 513, 515, 1, 0, 0, 0, 514, 512, 1, 0, 0, 0, 515, 524, 3, 28, 14, 
		0, 516, 518, 5, 289, 0, 0, 517, 516, 1, 0, 0, 0, 518, 519, 1, 0, 0, 0, 
		519, 517, 1, 0, 0, 0, 519, 520, 1, 0, 0, 0, 520, 521, 1, 0, 0, 0, 521, 
		523, 3, 28, 14, 0, 522, 517, 1, 0, 0, 0, 523, 526, 1, 0, 0, 0, 524, 522, 
		1, 0, 0, 0, 524, 525, 1, 0, 0, 0, 525, 21, 1, 0, 0, 0, 526, 524, 1, 0, 
		0, 0, 527, 532, 3, 24, 12, 0, 528, 531, 3, 14, 7, 0, 529, 531, 3, 46, 
		23, 0, 530, 528, 1, 0, 0, 0, 530, 529, 1, 0, 0, 0, 531, 534, 1, 0, 0, 
		0, 532, 530, 1, 0, 0, 0, 532, 533, 1, 0, 0, 0, 533, 536, 1, 0, 0, 0, 534, 
		532, 1, 0, 0, 0, 535, 537, 3, 26, 13, 0, 536, 535, 1, 0, 0, 0, 536, 537, 
		1, 0, 0, 0, 537, 23, 1, 0, 0, 0, 538, 546, 5, 220, 0, 0, 539, 541, 5, 
		289, 0, 0, 540, 539, 1, 0, 0, 0, 541, 544, 1, 0, 0, 0, 542, 540, 1, 0, 
		0, 0, 542, 543, 1, 0, 0, 0, 543, 545, 1, 0, 0, 0, 544, 542, 1, 0, 0, 0, 
		545, 547, 3, 28, 14, 0, 546, 542, 1, 0, 0, 0, 547, 548, 1, 0, 0, 0, 548, 
		546, 1, 0, 0, 0, 548, 549, 1, 0, 0, 0, 549, 550, 1, 0, 0, 0, 550, 551, 
		5, 283, 0, 0, 551, 25, 1, 0, 0, 0, 552, 553, 5, 220, 0, 0, 553, 554, 5, 
		200, 0, 0, 554, 555, 5, 283, 0, 0, 555, 27, 1, 0, 0, 0, 556, 560, 3, 34, 
		17, 0, 557, 559, 5, 289, 0, 0, 558, 557, 1, 0, 0, 0, 559, 562, 1, 0, 0, 
		0, 560, 558, 1, 0, 0, 0, 560, 561, 1, 0, 0, 0, 561, 563, 1, 0, 0, 0, 562, 
		560, 1, 0, 0, 0, 563, 567, 5, 15, 0, 0, 564, 566, 5, 289, 0, 0, 565, 564, 
		1, 0, 0, 0, 566, 569, 1, 0, 0, 0, 567, 565, 1, 0, 0, 0, 567, 568, 1, 0, 
		0, 0, 568, 570, 1, 0, 0, 0, 569, 567, 1, 0, 0, 0, 570, 578, 3, 36, 18, 
		0, 571, 573, 5, 289, 0, 0, 572, 571, 1, 0, 0, 0, 573, 576, 1, 0, 0, 0, 
		574, 572, 1, 0, 0, 0, 574, 575, 1, 0, 0, 0, 575, 577, 1, 0, 0, 0, 576, 
		574, 1, 0, 0, 0, 577, 579, 3, 30, 15, 0, 578, 574, 1, 0, 0, 0, 578, 579, 
		1, 0, 0, 0, 579, 587, 1, 0, 0, 0, 580, 582, 5, 289, 0, 0, 581, 580, 1, 
		0, 0, 0, 582, 585, 1, 0, 0, 0, 583, 581, 1, 0, 0, 0, 583, 584, 1, 0, 0, 
		0, 584, 586, 1, 0, 0, 0, 585, 583, 1, 0, 0, 0, 586, 588, 3, 32, 16, 0, 
		587, 583, 1, 0, 0, 0, 587, 588, 1, 0, 0, 0, 588, 29, 1, 0, 0, 0, 589, 
		593, 7, 79, 0, 0, 590, 592, 5, 289, 0, 0, 591, 590, 1, 0, 0, 0, 592, 595, 
		1, 0, 0, 0, 593, 591, 1, 0, 0, 0, 593, 594, 1, 0, 0, 0, 594, 598, 1, 0, 
		0, 0, 595, 593, 1, 0, 0, 0, 596, 599, 3, 54, 27, 0, 597, 599, 3, 52, 26, 
		0, 598, 596, 1, 0, 0, 0, 598, 597, 1, 0, 0, 0, 599, 31, 1, 0, 0, 0, 600, 
		604, 5, 202, 0, 0, 601, 603, 5, 289, 0, 0, 602, 601, 1, 0, 0, 0, 603, 
		606, 1, 0, 0, 0, 604, 602, 1, 0, 0, 0, 604, 605, 1, 0, 0, 0, 605, 609, 
		1, 0, 0, 0, 606, 604, 1, 0, 0, 0, 607, 610, 3, 54, 27, 0, 608, 610, 3, 
		52, 26, 0, 609, 607, 1, 0, 0, 0, 609, 608, 1, 0, 0, 0, 610, 33, 1, 0, 
		0, 0, 611, 616, 3, 54, 27, 0, 612, 616, 3, 52, 26, 0, 613, 616, 3, 44, 
		22, 0, 614, 616, 3, 50, 25, 0, 615, 611, 1, 0, 0, 0, 615, 612, 1, 0, 0, 
		0, 615, 613, 1, 0, 0, 0, 615, 614, 1, 0, 0, 0, 616, 35, 1, 0, 0, 0, 617, 
		622, 3, 54, 27, 0, 618, 622, 3, 52, 26, 0, 619, 622, 3, 44, 22, 0, 620, 
		622, 3, 50, 25, 0, 621, 617, 1, 0, 0, 0, 621, 618, 1, 0, 0, 0, 621, 619, 
		1, 0, 0, 0, 621, 620, 1, 0, 0, 0, 622, 37, 1, 0, 0, 0, 623, 625, 5, 48, 
		0, 0, 624, 626, 5, 283, 0, 0, 625, 624, 1, 0, 0, 0, 625, 626, 1, 0, 0, 
		0, 626, 39, 1, 0, 0, 0, 627, 629, 7, 80, 0, 0, 628, 630, 5, 283, 0, 0, 
		629, 628, 1, 0, 0, 0, 629, 630, 1, 0, 0, 0, 630, 41, 1, 0, 0, 0, 631, 
		632, 5, 252, 0, 0, 632, 634, 3, 54, 27, 0, 633, 635, 5, 283, 0, 0, 634, 
		633, 1, 0, 0, 0, 634, 635, 1, 0, 0, 0, 635, 43, 1, 0, 0, 0, 636, 638, 
		5, 284, 0, 0, 637, 639, 3, 46, 23, 0, 638, 637, 1, 0, 0, 0, 638, 639, 
		1, 0, 0, 0, 639, 640, 1, 0, 0, 0, 640, 641, 5, 284, 0, 0, 641, 45, 1, 
		0, 0, 0, 642, 645, 3, 50, 25, 0, 643, 645, 5, 289, 0, 0, 644, 642, 1, 
		0, 0, 0, 644, 643, 1, 0, 0, 0, 645, 646, 1, 0, 0, 0, 646, 644, 1, 0, 0, 
		0, 646, 647, 1, 0, 0, 0, 647, 47, 1, 0, 0, 0, 648, 653, 3, 50, 25, 0, 
		649, 653, 5, 25, 0, 0, 650, 653, 5, 220, 0, 0, 651, 653, 5, 289, 0, 0, 
		652, 648, 1, 0, 0, 0, 652, 649, 1, 0, 0, 0, 652, 650, 1, 0, 0, 0, 652, 
		651, 1, 0, 0, 0, 653, 654, 1, 0, 0, 0, 654, 652, 1, 0, 0, 0, 654, 655, 
		1, 0, 0, 0, 655, 49, 1, 0, 0, 0, 656, 664, 3, 52, 26, 0, 657, 664, 3, 
		54, 27, 0, 658, 664, 3, 56, 28, 0, 659, 664, 5, 292, 0, 0, 660, 664, 5, 
		283, 0, 0, 661, 664, 5, 88, 0, 0, 662, 664, 5, 223, 0, 0, 663, 656, 1, 
		0, 0, 0, 663, 657, 1, 0, 0, 0, 663, 658, 1, 0, 0, 0, 663, 659, 1, 0, 0, 
		0, 663, 660, 1, 0, 0, 0, 663, 661, 1, 0, 0, 0, 663, 662, 1, 0, 0, 0, 664, 
		665, 1, 0, 0, 0, 665, 663, 1, 0, 0, 0, 665, 666, 1, 0, 0, 0, 666, 51, 
		1, 0, 0, 0, 667, 670, 5, 287, 0, 0, 668, 670, 3, 58, 29, 0, 669, 667, 
		1, 0, 0, 0, 669, 668, 1, 0, 0, 0, 670, 53, 1, 0, 0, 0, 671, 672, 7, 81, 
		0, 0, 672, 55, 1, 0, 0, 0, 673, 674, 5, 288, 0, 0, 674, 57, 1, 0, 0, 0, 
		675, 676, 7, 82, 0, 0, 676, 59, 1, 0, 0, 0, 74, 72, 74, 81, 85, 87, 93, 
		98, 123, 148, 151, 154, 157, 177, 185, 217, 225, 231, 248, 321, 336, 358, 
		368, 374, 390, 399, 402, 405, 408, 411, 414, 434, 437, 445, 452, 459, 
		466, 473, 480, 484, 490, 498, 502, 506, 512, 519, 524, 530, 532, 536, 
		542, 548, 560, 567, 574, 578, 583, 587, 593, 598, 604, 609, 615, 621, 
		625, 629, 634, 638, 644, 646, 652, 654, 663, 665, 669
	];
}
