use serde::{Serialize, Serializer};
use std::fmt::{Display, Formatter};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct TerminalRgb {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

impl TerminalRgb {
    pub fn from_hex(hex: &str) -> Self {
        let red = u8::from_str_radix(&hex[1..3], 16).expect("valid terminal palette red");
        let green = u8::from_str_radix(&hex[3..5], 16).expect("valid terminal palette green");
        let blue = u8::from_str_radix(&hex[5..7], 16).expect("valid terminal palette blue");
        Self { red, green, blue }
    }

    pub const fn new(red: u8, green: u8, blue: u8) -> Self {
        Self { red, green, blue }
    }

    pub fn mixed_with(self, other: Self) -> Self {
        let mix = |own: u8, other: u8| u8::midpoint(own, other);
        Self::new(
            mix(self.red, other.red),
            mix(self.green, other.green),
            mix(self.blue, other.blue),
        )
    }

    pub fn red_unit(self) -> f64 {
        f64::from(self.red) / 255.0
    }

    pub fn green_unit(self) -> f64 {
        f64::from(self.green) / 255.0
    }

    pub fn blue_unit(self) -> f64 {
        f64::from(self.blue) / 255.0
    }
}

impl Display for TerminalRgb {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "#{:02x}{:02x}{:02x}",
            self.red, self.green, self.blue
        )
    }
}

impl Serialize for TerminalRgb {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TerminalPalette {
    pub id: &'static str,
    pub name: &'static str,
    pub primary: bool,
    pub foreground: &'static str,
    pub background: &'static str,
    pub cursor: &'static str,
    pub indexed: [&'static str; 16],
}

impl TerminalPalette {
    pub fn background_rgb(self) -> TerminalRgb {
        TerminalRgb::from_hex(self.background)
    }

    pub fn foreground_rgb(self) -> TerminalRgb {
        TerminalRgb::from_hex(self.foreground)
    }
}

pub const DEFAULT_TERMINAL_PALETTE_ID: &str = "gnome";
pub const PRIMARY_TERMINAL_PALETTE_IDS: &[&str] = &[
    "gnome",
    "dracula",
    "Catppuccin Mocha",
    "Catppuccin Latte",
    "Gruvbox",
    "Gruvbox Material",
    "solarized",
    "Solarized Light",
    "nord",
    "Tokyo Night",
    "Rosé Pine",
    "Github",
    "Vs Code",
    "Monokai Dark",
    "gnome-high-contrast",
];

pub const PALETTES: &[TerminalPalette] = &[
    TerminalPalette {
        id: "3024",
        name: "3024",
        primary: false,
        foreground: "#A5A2A2",
        background: "#090300",
        cursor: "#A5A2A2",
        indexed: [
            "#090300", "#DB2D20", "#01A252", "#FDED02", "#01A0E4", "#A16A94", "#B5E4F4", "#A5A2A2",
            "#5C5855", "#E8BBD0", "#3A3432", "#4A4543", "#807D7C", "#D6D5D4", "#CDAB53", "#F7F7F7",
        ],
    },
    TerminalPalette {
        id: "Aci",
        name: "Aci",
        primary: false,
        foreground: "#B4E1FD",
        background: "#0D1926",
        cursor: "#B4E1FD",
        indexed: [
            "#363636", "#FF0883", "#83FF08", "#FF8308", "#0883FF", "#8308FF", "#08FF83", "#B6B6B6",
            "#424242", "#FF1E8E", "#8EFF1E", "#FF8E1E", "#1E8EFF", "#8E1EFF", "#1EFF8E", "#C2C2C2",
        ],
    },
    TerminalPalette {
        id: "Aco",
        name: "Aco",
        primary: false,
        foreground: "#B4E1FD",
        background: "#1F1305",
        cursor: "#B4E1FD",
        indexed: [
            "#3F3F3F", "#FF0883", "#83FF08", "#FF8308", "#0883FF", "#8308FF", "#08FF83", "#BEBEBE",
            "#474747", "#FF1E8E", "#8EFF1E", "#FF8E1E", "#1E8EFF", "#8E1EFF", "#1EFF8E", "#C4C4C4",
        ],
    },
    TerminalPalette {
        id: "Adventure Time",
        name: "Adventure Time",
        primary: false,
        foreground: "#F8DCC0",
        background: "#1F1D45",
        cursor: "#F8DCC0",
        indexed: [
            "#050404", "#BD0013", "#4AB118", "#E7741E", "#0F4AC6", "#665993", "#70A598", "#F8DCC0",
            "#4E7CBF", "#FC5F5A", "#9EFF6E", "#EFC11A", "#1997C6", "#9B5953", "#C8FAF4", "#F6F5FB",
        ],
    },
    TerminalPalette {
        id: "Afterglow",
        name: "Afterglow",
        primary: false,
        foreground: "#D0D0D0",
        background: "#222222",
        cursor: "#D0D0D0",
        indexed: [
            "#151515", "#A53C23", "#7B9246", "#D3A04D", "#6C99BB", "#9F4E85", "#7DD6CF", "#D0D0D0",
            "#505050", "#A53C23", "#7B9246", "#D3A04D", "#547C99", "#9F4E85", "#7DD6CF", "#F5F5F5",
        ],
    },
    TerminalPalette {
        id: "Alien Blood",
        name: "Alien Blood",
        primary: false,
        foreground: "#637D75",
        background: "#0F1610",
        cursor: "#637D75",
        indexed: [
            "#112616", "#7F2B27", "#2F7E25", "#717F24", "#2F6A7F", "#47587F", "#327F77", "#647D75",
            "#3C4812", "#E08009", "#18E000", "#BDE000", "#00AAE0", "#0058E0", "#00E0C4", "#73FA91",
        ],
    },
    TerminalPalette {
        id: "Apprentice",
        name: "Apprentice",
        primary: false,
        foreground: "#BCBCBC",
        background: "#262626",
        cursor: "#BCBCBC",
        indexed: [
            "#1C1C1C", "#AF5F5F", "#5F875F", "#87875F", "#5F87AF", "#5F5F87", "#5F8787", "#6C6C6C",
            "#444444", "#FF8700", "#87AF87", "#FFFFAF", "#8FAFD7", "#8787AF", "#5FAFAF", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Argonaut",
        name: "Argonaut",
        primary: false,
        foreground: "#FFFAF4",
        background: "#0E1019",
        cursor: "#FFFAF4",
        indexed: [
            "#232323", "#FF000F", "#8CE10B", "#FFB900", "#008DF8", "#6D43A6", "#00D8EB", "#FFFFFF",
            "#444444", "#FF2740", "#ABE15B", "#FFD242", "#0092FF", "#9A5FEB", "#67FFF0", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Arthur",
        name: "Arthur",
        primary: false,
        foreground: "#DDEEDD",
        background: "#1C1C1C",
        cursor: "#DDEEDD",
        indexed: [
            "#3D352A", "#CD5C5C", "#86AF80", "#E8AE5B", "#6495ED", "#DEB887", "#B0C4DE", "#BBAA99",
            "#554444", "#CC5533", "#88AA22", "#FFA75D", "#87CEEB", "#996600", "#B0C4DE", "#DDCCBB",
        ],
    },
    TerminalPalette {
        id: "Atom",
        name: "Atom",
        primary: false,
        foreground: "#C5C8C6",
        background: "#161719",
        cursor: "#C5C8C6",
        indexed: [
            "#000000", "#FD5FF1", "#87C38A", "#FFD7B1", "#85BEFD", "#B9B6FC", "#85BEFD", "#E0E0E0",
            "#000000", "#FD5FF1", "#94FA36", "#F5FFA8", "#96CBFE", "#B9B6FC", "#85BEFD", "#E0E0E0",
        ],
    },
    TerminalPalette {
        id: "Aura",
        name: "Aura",
        primary: false,
        foreground: "#EDECEE",
        background: "#15141B",
        cursor: "#EDECEE",
        indexed: [
            "#110F18", "#FF6767", "#61FFCA", "#FFCA85", "#A277FF", "#A277FF", "#61FFCA", "#EDECEE",
            "#6D6D6D", "#FFCA85", "#A277FF", "#FFCA85", "#A277FF", "#A277FF", "#61FFCA", "#EDECEE",
        ],
    },
    TerminalPalette {
        id: "Ayu",
        name: "Ayu",
        primary: false,
        foreground: "#B3B1AD",
        background: "#0A0E14",
        cursor: "#E6B450",
        indexed: [
            "#0A0E14", "#FF3333", "#C2D94C", "#FF8F40", "#59C2FF", "#FFEE99", "#95E6CB", "#B3B1AD",
            "#4D5566", "#FF3333", "#C2D94C", "#FF8F40", "#59C2FF", "#FFEE99", "#95E6CB", "#B3B1AD",
        ],
    },
    TerminalPalette {
        id: "Ayu Mirage",
        name: "Ayu Mirage",
        primary: false,
        foreground: "#CBCCC6",
        background: "#1F2430",
        cursor: "#FFCC66",
        indexed: [
            "#1F2430", "#FF3333", "#BAE67E", "#FFA759", "#73D0FF", "#D4BFFF", "#95E6CB", "#CBCCC6",
            "#707A8C", "#FF3333", "#BAE67E", "#FFA759", "#73D0FF", "#D4BFFF", "#95E6CB", "#CBCCC6",
        ],
    },
    TerminalPalette {
        id: "Azu",
        name: "Azu",
        primary: false,
        foreground: "#D9E6F2",
        background: "#09111A",
        cursor: "#D9E6F2",
        indexed: [
            "#000000", "#AC6D74", "#74AC6D", "#ACA46D", "#6D74AC", "#A46DAC", "#6DACA4", "#E6E6E6",
            "#262626", "#D6B8BC", "#BCD6B8", "#D6D3B8", "#B8BCD6", "#D3B8D6", "#B8D6D3", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Belafonte",
        name: "Belafonte",
        primary: false,
        foreground: "#968C83",
        background: "#20111B",
        cursor: "#968C83",
        indexed: [
            "#20111B", "#BE100E", "#858162", "#EAA549", "#426A79", "#97522C", "#989A9C", "#968C83",
            "#5E5252", "#BE100E", "#858162", "#EAA549", "#426A79", "#97522C", "#989A9C", "#D5CCBA",
        ],
    },
    TerminalPalette {
        id: "Bim",
        name: "Bim",
        primary: false,
        foreground: "#A9BED8",
        background: "#012849",
        cursor: "#A9BED8",
        indexed: [
            "#2C2423", "#F557A0", "#A9EE55", "#F5A255", "#5EA2EC", "#A957EC", "#5EEEA0", "#918988",
            "#918988", "#F579B2", "#BBEE78", "#F5B378", "#81B3EC", "#BB79EC", "#81EEB2", "#F5EEEC",
        ],
    },
    TerminalPalette {
        id: "Birds Of Paradise",
        name: "Birds Of Paradise",
        primary: false,
        foreground: "#E0DBB7",
        background: "#2A1F1D",
        cursor: "#E0DBB7",
        indexed: [
            "#573D26", "#BE2D26", "#6BA18A", "#E99D2A", "#5A86AD", "#AC80A6", "#74A6AD", "#E0DBB7",
            "#9B6C4A", "#E84627", "#95D8BA", "#D0D150", "#B8D3ED", "#D19ECB", "#93CFD7", "#FFF9D5",
        ],
    },
    TerminalPalette {
        id: "Blazer",
        name: "Blazer",
        primary: false,
        foreground: "#D9E6F2",
        background: "#0D1926",
        cursor: "#D9E6F2",
        indexed: [
            "#000000", "#B87A7A", "#7AB87A", "#B8B87A", "#7A7AB8", "#B87AB8", "#7AB8B8", "#D9D9D9",
            "#262626", "#DBBDBD", "#BDDBBD", "#DBDBBD", "#BDBDDB", "#DBBDDB", "#BDDBDB", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Bluloco Light",
        name: "Bluloco Light",
        primary: false,
        foreground: "#383A42",
        background: "#F9F9F9",
        cursor: "#383A42",
        indexed: [
            "#D5D6DD", "#D52753", "#23974A", "#DF631C", "#275FE4", "#823FF1", "#27618D", "#000000",
            "#E4E5ED", "#FF6480", "#3CBC66", "#C5A332", "#0099E1", "#CE33C0", "#6D93BB", "#26272D",
        ],
    },
    TerminalPalette {
        id: "Bluloco Zsh Light",
        name: "Bluloco Zsh Light",
        primary: false,
        foreground: "#383A42",
        background: "#F9F9F9",
        cursor: "#383A42",
        indexed: [
            "#E4E5F1", "#D52753", "#23974A", "#DF631C", "#275FE4", "#823FF1", "#27618D", "#000000",
            "#5794DE", "#FF6480", "#3CBC66", "#C5A332", "#0099E1", "#CE33C0", "#6D93BB", "#26272D",
        ],
    },
    TerminalPalette {
        id: "Borland",
        name: "Borland",
        primary: false,
        foreground: "#FFFF4E",
        background: "#0000A4",
        cursor: "#FFFF4E",
        indexed: [
            "#4F4F4F", "#FF6C60", "#A8FF60", "#FFFFB6", "#96CBFE", "#FF73FD", "#C6C5FE", "#EEEEEE",
            "#7C7C7C", "#FFB6B0", "#CEFFAC", "#FFFFCC", "#B5DCFF", "#FF9CFE", "#DFDFFE", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Breath",
        name: "Breath",
        primary: false,
        foreground: "#17A88B",
        background: "#080D14",
        cursor: "#17A88B",
        indexed: [
            "#1E2229", "#ED1515", "#44853A", "#F67400", "#1D99F3", "#9B59B6", "#1ABC9C", "#FCFCFC",
            "#7F8C8D", "#C0392B", "#55A649", "#FDBC4B", "#3DAEE9", "#8E44AD", "#16A085", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Breath Silverfox",
        name: "Breath Silverfox",
        primary: false,
        foreground: "#BBBBBB",
        background: "#1E2229",
        cursor: "#BBBBBB",
        indexed: [
            "#1E2229", "#ED1515", "#44853A", "#F67400", "#1D99F3", "#9B59B6", "#1ABC9C", "#FCFCFC",
            "#7F8C8D", "#C0392B", "#55A649", "#FDBC4B", "#3DAEE9", "#8E44AD", "#16A085", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Breeze",
        name: "Breeze",
        primary: false,
        foreground: "#FCFCFC",
        background: "#232627",
        cursor: "#FCFCFC",
        indexed: [
            "#232627", "#ED1515", "#11D116", "#F67400", "#1D99F3", "#9B59B6", "#1ABC9C", "#FCFCFC",
            "#7F8C8D", "#C0392B", "#1CDC9A", "#FDBC4B", "#3DAEE9", "#8E44AD", "#16A085", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Broadcast",
        name: "Broadcast",
        primary: false,
        foreground: "#E6E1DC",
        background: "#2B2B2B",
        cursor: "#E6E1DC",
        indexed: [
            "#000000", "#DA4939", "#519F50", "#FFD24A", "#6D9CBE", "#D0D0FF", "#6E9CBE", "#FFFFFF",
            "#323232", "#FF7B6B", "#83D182", "#FFFF7C", "#9FCEF0", "#FFFFFF", "#A0CEF0", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Brogrammer",
        name: "Brogrammer",
        primary: false,
        foreground: "#D6DBE5",
        background: "#131313",
        cursor: "#D6DBE5",
        indexed: [
            "#1F1F1F", "#F81118", "#2DC55E", "#ECBA0F", "#2A84D2", "#4E5AB7", "#1081D6", "#D6DBE5",
            "#D6DBE5", "#DE352E", "#1DD361", "#F3BD09", "#1081D6", "#5350B9", "#0F7DDB", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "C64",
        name: "C64",
        primary: false,
        foreground: "#7869C4",
        background: "#40318D",
        cursor: "#7869C4",
        indexed: [
            "#090300", "#883932", "#55A049", "#BFCE72", "#40318D", "#8B3F96", "#67B6BD", "#FFFFFF",
            "#000000", "#883932", "#55A049", "#BFCE72", "#40318D", "#8B3F96", "#67B6BD", "#F7F7F7",
        ],
    },
    TerminalPalette {
        id: "Cai",
        name: "Cai",
        primary: false,
        foreground: "#D9E6F2",
        background: "#09111A",
        cursor: "#D9E6F2",
        indexed: [
            "#000000", "#CA274D", "#4DCA27", "#CAA427", "#274DCA", "#A427CA", "#27CAA4", "#808080",
            "#808080", "#E98DA3", "#A3E98D", "#E9D48D", "#8DA3E9", "#D48DE9", "#8DE9D4", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "campbell",
        name: "Campbell",
        primary: false,
        foreground: "#777777",
        background: "#0c0c0c",
        cursor: "#777777",
        indexed: [
            "#0c0c0c", "#c50f1f", "#13a10e", "#c19c00", "#0037da", "#881798", "#3a96dd", "#cccccc",
            "#767676", "#e74856", "#16c60c", "#f9f1a5", "#3b78ff", "#b4009e", "#61d6d6", "#f2f2f2",
        ],
    },
    TerminalPalette {
        id: "Catppuccin Frappé",
        name: "Catppuccin Frappé",
        primary: false,
        foreground: "#C6D0F5",
        background: "#303446",
        cursor: "#C6D0F5",
        indexed: [
            "#51576D", "#E78284", "#A6D189", "#E5C890", "#8CAAEE", "#F4B8E4", "#81C8BE", "#B5BFE2",
            "#626880", "#E78284", "#A6D189", "#E5C890", "#8CAAEE", "#F4B8E4", "#81C8BE", "#A5ADCE",
        ],
    },
    TerminalPalette {
        id: "Catppuccin Latte",
        name: "Catppuccin Latte",
        primary: true,
        foreground: "#4C4F69",
        background: "#EFF1F5",
        cursor: "#4C4F69",
        indexed: [
            "#5C5F77", "#D20F39", "#40A02B", "#DF8E1D", "#1E66F5", "#EA76CB", "#179299", "#ACB0BE",
            "#6C6F85", "#D20F39", "#40A02B", "#DF8E1D", "#1E66F5", "#EA76CB", "#179299", "#BCC0CC",
        ],
    },
    TerminalPalette {
        id: "Catppuccin Macchiato",
        name: "Catppuccin Macchiato",
        primary: false,
        foreground: "#CAD3F5",
        background: "#24273A",
        cursor: "#CAD3F5",
        indexed: [
            "#494D64", "#ED8796", "#A6DA95", "#EED49F", "#8AADF4", "#F5BDE6", "#8BD5CA", "#B8C0E0",
            "#5B6078", "#ED8796", "#A6DA95", "#EED49F", "#8AADF4", "#F5BDE6", "#8BD5CA", "#A5ADCB",
        ],
    },
    TerminalPalette {
        id: "Catppuccin Mocha",
        name: "Catppuccin Mocha",
        primary: true,
        foreground: "#CDD6F4",
        background: "#1E1E2E",
        cursor: "#CDD6F4",
        indexed: [
            "#45475A", "#F38BA8", "#A6E3A1", "#F9E2AF", "#89B4FA", "#F5C2E7", "#94E2D5", "#BAC2DE",
            "#585B70", "#F38BA8", "#A6E3A1", "#F9E2AF", "#89B4FA", "#F5C2E7", "#94E2D5", "#A6ADC8",
        ],
    },
    TerminalPalette {
        id: "Chalk",
        name: "Chalk",
        primary: false,
        foreground: "#D4D4D4",
        background: "#2D2D2D",
        cursor: "#D4D4D4",
        indexed: [
            "#646464", "#F58E8E", "#A9D3AB", "#FED37E", "#7AABD4", "#D6ADD5", "#79D4D5", "#D4D4D4",
            "#646464", "#F58E8E", "#A9D3AB", "#FED37E", "#7AABD4", "#D6ADD5", "#79D4D5", "#D4D4D4",
        ],
    },
    TerminalPalette {
        id: "Chalkboard",
        name: "Chalkboard",
        primary: false,
        foreground: "#D9E6F2",
        background: "#29262F",
        cursor: "#D9E6F2",
        indexed: [
            "#000000", "#C37372", "#72C373", "#C2C372", "#7372C3", "#C372C2", "#72C2C3", "#D9D9D9",
            "#323232", "#DBAAAA", "#AADBAA", "#DADBAA", "#AAAADB", "#DBAADA", "#AADADB", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Chameleon",
        name: "Chameleon",
        primary: false,
        foreground: "#DEDEDE",
        background: "#2C2C2C",
        cursor: "#DEDEDE",
        indexed: [
            "#2C2C2C", "#CC231C", "#689D69", "#D79922", "#366B71", "#4E5165", "#458587", "#C8BB97",
            "#777777", "#CC231C", "#689D69", "#D79922", "#366B71", "#4E5165", "#458587", "#C8BB97",
        ],
    },
    TerminalPalette {
        id: "Ciapre",
        name: "Ciapre",
        primary: false,
        foreground: "#AEA47A",
        background: "#191C27",
        cursor: "#AEA47A",
        indexed: [
            "#181818", "#810009", "#48513B", "#CC8B3F", "#576D8C", "#724D7C", "#5C4F4B", "#AEA47F",
            "#555555", "#AC3835", "#A6A75D", "#DCDF7C", "#3097C6", "#D33061", "#F3DBB2", "#F4F4F4",
        ],
    },
    TerminalPalette {
        id: "Clrs",
        name: "Clrs",
        primary: false,
        foreground: "#262626",
        background: "#FFFFFF",
        cursor: "#262626",
        indexed: [
            "#000000", "#F8282A", "#328A5D", "#FA701D", "#135CD0", "#9F00BD", "#33C3C1", "#B3B3B3",
            "#555753", "#FB0416", "#2CC631", "#FDD727", "#1670FF", "#E900B0", "#3AD5CE", "#EEEEEC",
        ],
    },
    TerminalPalette {
        id: "Cobalt 2",
        name: "Cobalt 2",
        primary: false,
        foreground: "#FFFFFF",
        background: "#132738",
        cursor: "#FFFFFF",
        indexed: [
            "#000000", "#FF0000", "#38DE21", "#FFE50A", "#1460D2", "#FF005D", "#00BBBB", "#BBBBBB",
            "#555555", "#F40E17", "#3BD01D", "#EDC809", "#5555FF", "#FF55FF", "#6AE3FA", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Cobalt Neon",
        name: "Cobalt Neon",
        primary: false,
        foreground: "#8FF586",
        background: "#142838",
        cursor: "#8FF586",
        indexed: [
            "#142631", "#FF2320", "#3BA5FF", "#E9E75C", "#8FF586", "#781AA0", "#8FF586", "#BA46B2",
            "#FFF688", "#D4312E", "#8FF586", "#E9F06D", "#3C7DD2", "#8230A7", "#6CBC67", "#8FF586",
        ],
    },
    TerminalPalette {
        id: "Colorcli",
        name: "Colorcli",
        primary: false,
        foreground: "#005F87",
        background: "#FFFFFF",
        cursor: "#005F87",
        indexed: [
            "#000000", "#D70000", "#5FAF00", "#5FAF00", "#005F87", "#D70000", "#5F5F5F", "#E4E4E4",
            "#5F5F5F", "#D70000", "#5F5F5F", "#FFFF00", "#0087AF", "#0087AF", "#0087AF", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Crayon Pony Fish",
        name: "Crayon Pony Fish",
        primary: false,
        foreground: "#68525A",
        background: "#150707",
        cursor: "#68525A",
        indexed: [
            "#2B1B1D", "#91002B", "#579524", "#AB311B", "#8C87B0", "#692F50", "#E8A866", "#68525A",
            "#3D2B2E", "#C5255D", "#8DFF57", "#C8381D", "#CFC9FF", "#FC6CBA", "#FFCEAF", "#B0949D",
        ],
    },
    TerminalPalette {
        id: "Dark Pastel",
        name: "Dark Pastel",
        primary: false,
        foreground: "#FFFFFF",
        background: "#000000",
        cursor: "#FFFFFF",
        indexed: [
            "#000000", "#FF5555", "#55FF55", "#FFFF55", "#5555FF", "#FF55FF", "#55FFFF", "#BBBBBB",
            "#555555", "#FF5555", "#55FF55", "#FFFF55", "#5555FF", "#FF55FF", "#55FFFF", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Darkside",
        name: "Darkside",
        primary: false,
        foreground: "#BABABA",
        background: "#222324",
        cursor: "#BABABA",
        indexed: [
            "#000000", "#E8341C", "#68C256", "#F2D42C", "#1C98E8", "#8E69C9", "#1C98E8", "#BABABA",
            "#000000", "#E05A4F", "#77B869", "#EFD64B", "#387CD3", "#957BBE", "#3D97E2", "#BABABA",
        ],
    },
    TerminalPalette {
        id: "Dehydration",
        name: "Dehydration",
        primary: false,
        foreground: "#CCCCCC",
        background: "#333333",
        cursor: "#CCCCCC",
        indexed: [
            "#333333", "#FF5555", "#5FD38D", "#FF9955", "#3771C8", "#BC5FD3", "#5FD3BC", "#999999",
            "#666666", "#FF8080", "#87DEAA", "#FFB380", "#5F8DD3", "#CD87DE", "#87DECD", "#CCCCCC",
        ],
    },
    TerminalPalette {
        id: "Desert",
        name: "Desert",
        primary: false,
        foreground: "#FFFFFF",
        background: "#333333",
        cursor: "#FFFFFF",
        indexed: [
            "#4D4D4D", "#FF2B2B", "#98FB98", "#F0E68C", "#CD853F", "#FFDEAD", "#FFA0A0", "#F5DEB3",
            "#555555", "#FF5555", "#55FF55", "#FFFF55", "#87CEFF", "#FF55FF", "#FFD700", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Dimmed Monokai",
        name: "Dimmed Monokai",
        primary: false,
        foreground: "#B9BCBA",
        background: "#1F1F1F",
        cursor: "#B9BCBA",
        indexed: [
            "#3A3D43", "#BE3F48", "#879A3B", "#C5A635", "#4F76A1", "#855C8D", "#578FA4", "#B9BCBA",
            "#888987", "#FB001F", "#0F722F", "#C47033", "#186DE3", "#FB0067", "#2E706D", "#FDFFB9",
        ],
    },
    TerminalPalette {
        id: "Dissonance",
        name: "Dissonance",
        primary: false,
        foreground: "#FFFFFF",
        background: "#000000",
        cursor: "#DC322F",
        indexed: [
            "#000000", "#DC322F", "#56DB3A", "#FF8400", "#0084D4", "#B729D9", "#CCCCFF", "#FFFFFF",
            "#D6DBE5", "#DC322F", "#56DB3A", "#FF8400", "#0084D4", "#B729D9", "#CCCCFF", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "dracula",
        name: "Dracula",
        primary: true,
        foreground: "#f8f8f2",
        background: "#282a36",
        cursor: "#f8f8f2",
        indexed: [
            "#21222c", "#ff5555", "#50fa7b", "#f1fa8c", "#bd93f9", "#ff79c6", "#8be9fd", "#f8f8f2",
            "#6272a4", "#ff6e6e", "#69ff94", "#ffffa5", "#d6acff", "#ff92df", "#a4ffff", "#ffffff",
        ],
    },
    TerminalPalette {
        id: "Earthsong",
        name: "Earthsong",
        primary: false,
        foreground: "#E5C7A9",
        background: "#292520",
        cursor: "#E5C7A9",
        indexed: [
            "#121418", "#C94234", "#85C54C", "#F5AE2E", "#1398B9", "#D0633D", "#509552", "#E5C6AA",
            "#675F54", "#FF645A", "#98E036", "#E0D561", "#5FDAFF", "#FF9269", "#84F088", "#F6F7EC",
        ],
    },
    TerminalPalette {
        id: "Elemental",
        name: "Elemental",
        primary: false,
        foreground: "#807A74",
        background: "#22211D",
        cursor: "#807A74",
        indexed: [
            "#3C3C30", "#98290F", "#479A43", "#7F7111", "#497F7D", "#7F4E2F", "#387F58", "#807974",
            "#555445", "#E0502A", "#61E070", "#D69927", "#79D9D9", "#CD7C54", "#59D599", "#FFF1E9",
        ],
    },
    TerminalPalette {
        id: "Elementary",
        name: "Elementary",
        primary: false,
        foreground: "#F2F2F2",
        background: "#101010",
        cursor: "#F2F2F2",
        indexed: [
            "#303030", "#E1321A", "#6AB017", "#FFC005", "#004F9E", "#EC0048", "#2AA7E7", "#F2F2F2",
            "#5D5D5D", "#FF361E", "#7BC91F", "#FFD00A", "#0071FF", "#FF1D62", "#4BB8FD", "#A020F0",
        ],
    },
    TerminalPalette {
        id: "Elic",
        name: "Elic",
        primary: false,
        foreground: "#F2F2F2",
        background: "#4A453E",
        cursor: "#F2F2F2",
        indexed: [
            "#303030", "#E1321A", "#6AB017", "#FFC005", "#729FCF", "#EC0048", "#F2F2F2", "#2AA7E7",
            "#5D5D5D", "#FF361E", "#7BC91F", "#FFD00A", "#0071FF", "#FF1D62", "#4BB8FD", "#A020F0",
        ],
    },
    TerminalPalette {
        id: "Elio",
        name: "Elio",
        primary: false,
        foreground: "#F2F2F2",
        background: "#041A3B",
        cursor: "#F2F2F2",
        indexed: [
            "#303030", "#E1321A", "#6AB017", "#FFC005", "#729FCF", "#EC0048", "#2AA7E7", "#F2F2F2",
            "#5D5D5D", "#FF361E", "#7BC91F", "#FFD00A", "#0071FF", "#FF1D62", "#4BB8FD", "#A020F0",
        ],
    },
    TerminalPalette {
        id: "Espresso",
        name: "Espresso",
        primary: false,
        foreground: "#FFFFFF",
        background: "#323232",
        cursor: "#FFFFFF",
        indexed: [
            "#353535", "#D25252", "#A5C261", "#FFC66D", "#6C99BB", "#D197D9", "#BED6FF", "#EEEEEC",
            "#535353", "#F00C0C", "#C2E075", "#E1E48B", "#8AB7D9", "#EFB5F7", "#DCF4FF", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Espresso Libre",
        name: "Espresso Libre",
        primary: false,
        foreground: "#B8A898",
        background: "#2A211C",
        cursor: "#B8A898",
        indexed: [
            "#000000", "#CC0000", "#1A921C", "#F0E53A", "#0066FF", "#C5656B", "#06989A", "#D3D7CF",
            "#555753", "#EF2929", "#9AFF87", "#FFFB5C", "#43A8ED", "#FF818A", "#34E2E2", "#EEEEEC",
        ],
    },
    TerminalPalette {
        id: "Everblush",
        name: "Everblush",
        primary: false,
        foreground: "#DADADA",
        background: "#141B1E",
        cursor: "#DADADA",
        indexed: [
            "#232A2D", "#E57474", "#8CCF7E", "#E5C76B", "#67B0E8", "#C47FD5", "#6CBFBF", "#B3B9B8",
            "#2D3437", "#EF7E7E", "#96D988", "#F4D67A", "#71BAF2", "#CE89DF", "#67CBE7", "#BDC3C2",
        ],
    },
    TerminalPalette {
        id: "Everforest",
        name: "Everforest",
        primary: false,
        foreground: "#D3C6AA",
        background: "#2D353B",
        cursor: "#D3C6AA",
        indexed: [
            "#4B565C", "#E67E80", "#A7C080", "#DBBC7F", "#7FBBB3", "#D699B6", "#83C092", "#D3C6AA",
            "#5C6A72", "#F85552", "#8DA101", "#DFA000", "#3A94C5", "#DF69BA", "#35A77C", "#DFDDC8",
        ],
    },
    TerminalPalette {
        id: "Fairy Floss",
        name: "Fairy Floss",
        primary: false,
        foreground: "#C2FFDF",
        background: "#5A5475",
        cursor: "#FFB8D1",
        indexed: [
            "#42395D", "#A8757B", "#FF857F", "#E6C000", "#AE81FF", "#716799", "#C2FFDF", "#F8F8F2",
            "#75507B", "#FFB8D1", "#F1568E", "#D5A425", "#C5A3FF", "#8077A8", "#C2FFFF", "#F8F8F0",
        ],
    },
    TerminalPalette {
        id: "Fairy Floss Dark",
        name: "Fairy Floss Dark",
        primary: false,
        foreground: "#C2FFDF",
        background: "#42395D",
        cursor: "#FFB8D1",
        indexed: [
            "#42395D", "#A8757B", "#FF857F", "#E6C000", "#AE81FF", "#716799", "#C2FFDF", "#F8F8F2",
            "#75507B", "#FFB8D1", "#F1568E", "#D5A425", "#C5A3FF", "#8077A8", "#C2FFFF", "#F8F8F0",
        ],
    },
    TerminalPalette {
        id: "Fishtank",
        name: "Fishtank",
        primary: false,
        foreground: "#ECF0FE",
        background: "#232537",
        cursor: "#ECF0FE",
        indexed: [
            "#03073C", "#C6004A", "#ACF157", "#FECD5E", "#525FB8", "#986F82", "#968763", "#ECF0FC",
            "#6C5B30", "#DA4B8A", "#DBFFA9", "#FEE6A9", "#B2BEFA", "#FDA5CD", "#A5BD86", "#F6FFEC",
        ],
    },
    TerminalPalette {
        id: "Flat",
        name: "Flat",
        primary: false,
        foreground: "#1ABC9C",
        background: "#1F2D3A",
        cursor: "#1ABC9C",
        indexed: [
            "#2C3E50", "#C0392B", "#27AE60", "#F39C12", "#2980B9", "#8E44AD", "#16A085", "#BDC3C7",
            "#34495E", "#E74C3C", "#2ECC71", "#F1C40F", "#3498DB", "#9B59B6", "#2AA198", "#ECF0F1",
        ],
    },
    TerminalPalette {
        id: "Flat Remix",
        name: "Flat Remix",
        primary: false,
        foreground: "#FFFFFF",
        background: "#272A34",
        cursor: "#FFFFFF",
        indexed: [
            "#1F2229", "#D41919", "#5EBDAB", "#FEA44C", "#367BF0", "#BF2E5D", "#49AEE6", "#E6E6E6",
            "#8C42AB", "#EC0101", "#47D4B9", "#FF8A18", "#277FFF", "#D71655", "#05A1F7", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Flatland",
        name: "Flatland",
        primary: false,
        foreground: "#B8DBEF",
        background: "#1D1F21",
        cursor: "#B8DBEF",
        indexed: [
            "#1D1D19", "#F18339", "#9FD364", "#F4EF6D", "#5096BE", "#695ABC", "#D63865", "#FFFFFF",
            "#1D1D19", "#D22A24", "#A7D42C", "#FF8949", "#61B9D0", "#695ABC", "#D63865", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Foxnightly",
        name: "Foxnightly",
        primary: false,
        foreground: "#D7D7DB",
        background: "#2A2A2E",
        cursor: "#D7D7DB",
        indexed: [
            "#2A2A2E", "#B98EFF", "#FF7DE9", "#729FCF", "#66A05B", "#75507B", "#ACACAE", "#FFFFFF",
            "#A40000", "#BF4040", "#66A05B", "#FFB86C", "#729FCF", "#8F5902", "#C4A000", "#5C3566",
        ],
    },
    TerminalPalette {
        id: "Freya",
        name: "Freya",
        primary: false,
        foreground: "#94A3A5",
        background: "#252E32",
        cursor: "#839496",
        indexed: [
            "#073642", "#DC322F", "#859900", "#B58900", "#268BD2", "#EC0048", "#2AA198", "#94A3A5",
            "#586E75", "#CB4B16", "#859900", "#B58900", "#268BD2", "#D33682", "#2AA198", "#6C71C4",
        ],
    },
    TerminalPalette {
        id: "Frontend Delight",
        name: "Frontend Delight",
        primary: false,
        foreground: "#ADADAD",
        background: "#1B1C1D",
        cursor: "#ADADAD",
        indexed: [
            "#242526", "#F8511B", "#565747", "#FA771D", "#2C70B7", "#F02E4F", "#3CA1A6", "#ADADAD",
            "#5FAC6D", "#F74319", "#74EC4C", "#FDC325", "#3393CA", "#E75E4F", "#4FBCE6", "#8C735B",
        ],
    },
    TerminalPalette {
        id: "Frontend Fun Forrest",
        name: "Frontend Fun Forrest",
        primary: false,
        foreground: "#DEC165",
        background: "#251200",
        cursor: "#DEC165",
        indexed: [
            "#000000", "#D6262B", "#919C00", "#BE8A13", "#4699A3", "#8D4331", "#DA8213", "#DDC265",
            "#7F6A55", "#E55A1C", "#BFC65A", "#FFCB1B", "#7CC9CF", "#D26349", "#E6A96B", "#FFEAA3",
        ],
    },
    TerminalPalette {
        id: "Frontend Galaxy",
        name: "Frontend Galaxy",
        primary: false,
        foreground: "#FFFFFF",
        background: "#1D2837",
        cursor: "#FFFFFF",
        indexed: [
            "#000000", "#F9555F", "#21B089", "#FEF02A", "#589DF6", "#944D95", "#1F9EE7", "#BBBBBB",
            "#555555", "#FA8C8F", "#35BB9A", "#FFFF55", "#589DF6", "#E75699", "#3979BC", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Geohot",
        name: "Geohot",
        primary: false,
        foreground: "#FFFFFF",
        background: "#1F1E1F",
        cursor: "#FFFFFF",
        indexed: [
            "#F9F5F5", "#CC0000", "#1F1E1F", "#ADA110", "#FF004E", "#75507B", "#06919A", "#FFFFFF",
            "#555753", "#EF2929", "#FF0000", "#ADA110", "#5F4AA6", "#B74438", "#408F0C", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Github",
        name: "Github",
        primary: true,
        foreground: "#8B949E",
        background: "#101216",
        cursor: "#C9D1D9",
        indexed: [
            "#000000", "#F78166", "#56D364", "#E3B341", "#6CA4F8", "#DB61A2", "#2B7489", "#FFFFFF",
            "#4D4D4D", "#F78166", "#56D364", "#E3B341", "#6CA4F8", "#DB61A2", "#2B7489", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "gnome",
        name: "GNOME",
        primary: true,
        foreground: "#ffffff",
        background: "#1c1c1f",
        cursor: "#ffffff",
        indexed: [
            "#241f31", "#c01c28", "#2ec27e", "#f5c211", "#1e78e4", "#9841bb", "#0ab9dc", "#c0bfbc",
            "#5e5c64", "#ed333b", "#57e389", "#f8e45c", "#51a1ff", "#c061cb", "#4fd2fd", "#f6f5f4",
        ],
    },
    TerminalPalette {
        id: "GNOME Legacy",
        name: "GNOME (Legacy)",
        primary: false,
        foreground: "#D0CFCC",
        background: "#171421",
        cursor: "#D0CFCC",
        indexed: [
            "#171421", "#C01C28", "#26A269", "#A2734C", "#12488B", "#A347BA", "#2AA1B3", "#D0CFCC",
            "#5E5C64", "#F66151", "#33DA7A", "#E9AD0C", "#2A7BDE", "#C061CD", "#33C7DE", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Gogh",
        name: "Gogh",
        primary: false,
        foreground: "#BFC7D5",
        background: "#292D3E",
        cursor: "#BFC7D5",
        indexed: [
            "#292D3E", "#F07178", "#62DE84", "#FFCB6B", "#75A1FF", "#F580FF", "#60BAEC", "#ABB2BF",
            "#959DCB", "#F07178", "#C3E88D", "#FF5572", "#82AAFF", "#FFCB6B", "#676E95", "#FFFEFE",
        ],
    },
    TerminalPalette {
        id: "Gooey",
        name: "Gooey",
        primary: false,
        foreground: "#EBEEF9",
        background: "#0D101B",
        cursor: "#EBEEF9",
        indexed: [
            "#000009", "#BB4F6C", "#72CCAE", "#C65E3D", "#58B6CA", "#6488C4", "#8D84C6", "#858893",
            "#1F222D", "#EE829F", "#A5FFE1", "#F99170", "#8BE9FD", "#97BBF7", "#C0B7F9", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Google",
        name: "Google",
        primary: false,
        foreground: "#E8EAED",
        background: "#202124",
        cursor: "#E8EAED",
        indexed: [
            "#202124", "#EA4335", "#34A853", "#FBBC04", "#4285F4", "#A142F4", "#24C1E0", "#E8EAED",
            "#5F6368", "#EA4335", "#34A853", "#FBBC05", "#4285F4", "#A142F4", "#24C1E0", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Gotham",
        name: "Gotham",
        primary: false,
        foreground: "#98D1CE",
        background: "#0A0F14",
        cursor: "#98D1CE",
        indexed: [
            "#0A0F14", "#C33027", "#26A98B", "#EDB54B", "#195465", "#4E5165", "#33859D", "#98D1CE",
            "#10151B", "#D26939", "#081F2D", "#245361", "#093748", "#888BA5", "#599CAA", "#D3EBE9",
        ],
    },
    TerminalPalette {
        id: "Grape",
        name: "Grape",
        primary: false,
        foreground: "#9F9FA1",
        background: "#171423",
        cursor: "#9F9FA1",
        indexed: [
            "#2D283F", "#ED2261", "#1FA91B", "#8DDC20", "#487DF4", "#8D35C9", "#3BDEED", "#9E9EA0",
            "#59516A", "#F0729A", "#53AA5E", "#B2DC87", "#A9BCEC", "#AD81C2", "#9DE3EB", "#A288F7",
        ],
    },
    TerminalPalette {
        id: "Grass",
        name: "Grass",
        primary: false,
        foreground: "#FFF0A5",
        background: "#13773D",
        cursor: "#FFF0A5",
        indexed: [
            "#000000", "#BB0000", "#00BB00", "#E7B000", "#0000A3", "#950062", "#00BBBB", "#BBBBBB",
            "#555555", "#BB0000", "#00BB00", "#E7B000", "#0000BB", "#FF55FF", "#55FFFF", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Gruvbox",
        name: "Gruvbox",
        primary: true,
        foreground: "#EBDBB2",
        background: "#282828",
        cursor: "#EBDBB2",
        indexed: [
            "#282828", "#CC241D", "#98971A", "#D79921", "#458588", "#B16286", "#689D6A", "#A89984",
            "#928374", "#FB4934", "#B8BB26", "#FABD2F", "#83A598", "#D3869B", "#8EC07C", "#EBDBB2",
        ],
    },
    TerminalPalette {
        id: "Gruvbox Material",
        name: "Gruvbox Material",
        primary: true,
        foreground: "#D4BE98",
        background: "#282828",
        cursor: "#D4BE98",
        indexed: [
            "#3C3836", "#EA6962", "#A9B665", "#D8A657", "#7DAEA3", "#D3869B", "#89B482", "#D4BE98",
            "#3C3836", "#EA6962", "#A9B665", "#D8A657", "#7DAEA3", "#D3869B", "#89B482", "#D4BE98",
        ],
    },
    TerminalPalette {
        id: "Hardcore",
        name: "Hardcore",
        primary: false,
        foreground: "#A0A0A0",
        background: "#121212",
        cursor: "#A0A0A0",
        indexed: [
            "#1B1D1E", "#F92672", "#A6E22E", "#FD971F", "#66D9EF", "#9E6FFE", "#5E7175", "#CCCCC6",
            "#505354", "#FF669D", "#BEED5F", "#E6DB74", "#66D9EF", "#9E6FFE", "#A3BABF", "#F8F8F2",
        ],
    },
    TerminalPalette {
        id: "Harper",
        name: "Harper",
        primary: false,
        foreground: "#A8A49D",
        background: "#010101",
        cursor: "#A8A49D",
        indexed: [
            "#010101", "#F8B63F", "#7FB5E1", "#D6DA25", "#489E48", "#B296C6", "#F5BFD7", "#A8A49D",
            "#726E6A", "#F8B63F", "#7FB5E1", "#D6DA25", "#489E48", "#B296C6", "#F5BFD7", "#FEFBEA",
        ],
    },
    TerminalPalette {
        id: "Hemisu",
        name: "Hemisu",
        primary: false,
        foreground: "#FFFFFF",
        background: "#000000",
        cursor: "#BAFFAA",
        indexed: [
            "#444444", "#FF0054", "#B1D630", "#9D895E", "#67BEE3", "#B576BC", "#569A9F", "#EDEDED",
            "#777777", "#D65E75", "#BAFFAA", "#ECE1C8", "#9FD3E5", "#DEB3DF", "#B6E0E5", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "gnome-high-contrast",
        name: "High Contrast",
        primary: true,
        foreground: "#cfcfcf",
        background: "#000000",
        cursor: "#cfcfcf",
        indexed: [
            "#1e1e1e", "#c01c28", "#26a269", "#a2734c", "#12488b", "#a347ba", "#2aa1b3", "#cfcfcf",
            "#5d5d5d", "#f66151", "#33d17a", "#e9ad0c", "#2a7bde", "#c061cb", "#33c7de", "#ffffff",
        ],
    },
    TerminalPalette {
        id: "Highway",
        name: "Highway",
        primary: false,
        foreground: "#EDEDED",
        background: "#222225",
        cursor: "#EDEDED",
        indexed: [
            "#000000", "#D00E18", "#138034", "#FFCB3E", "#006BB3", "#6B2775", "#384564", "#EDEDED",
            "#5D504A", "#F07E18", "#B1D130", "#FFF120", "#4FC2FD", "#DE0071", "#5D504A", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Hipster Green",
        name: "Hipster Green",
        primary: false,
        foreground: "#84C138",
        background: "#100B05",
        cursor: "#84C138",
        indexed: [
            "#000000", "#B6214A", "#00A600", "#BFBF00", "#246EB2", "#B200B2", "#00A6B2", "#BFBFBF",
            "#666666", "#E50000", "#86A93E", "#E5E500", "#0000FF", "#E500E5", "#00E5E5", "#E5E5E5",
        ],
    },
    TerminalPalette {
        id: "Homebrew",
        name: "Homebrew",
        primary: false,
        foreground: "#00FF00",
        background: "#000000",
        cursor: "#00FF00",
        indexed: [
            "#000000", "#990000", "#00A600", "#999900", "#0000B2", "#B200B2", "#00A6B2", "#BFBFBF",
            "#666666", "#E50000", "#00D900", "#E5E500", "#0000FF", "#E500E5", "#00E5E5", "#E5E5E5",
        ],
    },
    TerminalPalette {
        id: "Homebrew Light",
        name: "Homebrew Light",
        primary: false,
        foreground: "#000000",
        background: "#FFFFFF",
        cursor: "#000000",
        indexed: [
            "#000000", "#990000", "#00A600", "#999900", "#0000B2", "#B200B2", "#00A6B2", "#BFBFBF",
            "#666666", "#E50000", "#00D900", "#E5E500", "#0000FF", "#E500E5", "#00E5E5", "#E5E5E5",
        ],
    },
    TerminalPalette {
        id: "Homebrew Ocean",
        name: "Homebrew Ocean",
        primary: false,
        foreground: "#FFFFFF",
        background: "#224FBC",
        cursor: "#FFFFFF",
        indexed: [
            "#000000", "#990000", "#00A600", "#999900", "#0000B2", "#B200B2", "#00A6B2", "#BFBFBF",
            "#666666", "#E50000", "#00D900", "#E5E500", "#0000FF", "#E500E5", "#00E5E5", "#E5E5E5",
        ],
    },
    TerminalPalette {
        id: "Horizon",
        name: "Horizon",
        primary: false,
        foreground: "#FDF0ED",
        background: "#1C1E26",
        cursor: "#FDF0ED",
        indexed: [
            "#16161C", "#E95678", "#29D398", "#FAB795", "#26BBD9", "#EE64AE", "#59E3E3", "#FADAD1",
            "#232530", "#EC6A88", "#3FDAA4", "#FBC3A7", "#3FC6DE", "#F075B7", "#6BE6E6", "#FDF0ED",
        ],
    },
    TerminalPalette {
        id: "Hurtado",
        name: "Hurtado",
        primary: false,
        foreground: "#DBDBDB",
        background: "#000000",
        cursor: "#DBDBDB",
        indexed: [
            "#575757", "#FF1B00", "#A5E055", "#FBE74A", "#496487", "#FD5FF1", "#86E9FE", "#CBCCCB",
            "#262626", "#D51D00", "#A5DF55", "#FBE84A", "#89BEFF", "#C001C1", "#86EAFE", "#DBDBDB",
        ],
    },
    TerminalPalette {
        id: "Hybrid",
        name: "Hybrid",
        primary: false,
        foreground: "#94A3A5",
        background: "#141414",
        cursor: "#94A3A5",
        indexed: [
            "#282A2E", "#A54242", "#8C9440", "#DE935F", "#5F819D", "#85678F", "#5E8D87", "#969896",
            "#373B41", "#CC6666", "#B5BD68", "#F0C674", "#81A2BE", "#B294BB", "#8ABEB7", "#C5C8C6",
        ],
    },
    TerminalPalette {
        id: "Ibm 3270 (High Contrast)",
        name: "Ibm 3270 (High Contrast)",
        primary: false,
        foreground: "#FDFDFD",
        background: "#000000",
        cursor: "#FDFDFD",
        indexed: [
            "#000000", "#FF0000", "#00FF00", "#FFFF00", "#00BFFF", "#FFC0CB", "#40E0D0", "#BEBEBE",
            "#414141", "#FFA500", "#98FB98", "#FFFF00", "#0000CD", "#A020F0", "#AEEEEE", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Ibm3270",
        name: "Ibm3270",
        primary: false,
        foreground: "#FDFDFD",
        background: "#000000",
        cursor: "#FDFDFD",
        indexed: [
            "#222222", "#F01818", "#24D830", "#F0D824", "#7890F0", "#F078D8", "#54E4E4", "#A5A5A5",
            "#888888", "#EF8383", "#7ED684", "#EFE28B", "#B3BFEF", "#EFB3E3", "#9CE2E2", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Ic Green Ppl",
        name: "Ic Green Ppl",
        primary: false,
        foreground: "#D9EFD3",
        background: "#3A3D3F",
        cursor: "#D9EFD3",
        indexed: [
            "#1F1F1F", "#FB002A", "#339C24", "#659B25", "#149B45", "#53B82C", "#2CB868", "#E0FFEF",
            "#032710", "#A7FF3F", "#9FFF6D", "#D2FF6D", "#72FFB5", "#50FF3E", "#22FF71", "#DAEFD0",
        ],
    },
    TerminalPalette {
        id: "Ic Orange Ppl",
        name: "Ic Orange Ppl",
        primary: false,
        foreground: "#FFCB83",
        background: "#262626",
        cursor: "#FFCB83",
        indexed: [
            "#000000", "#C13900", "#A4A900", "#CAAF00", "#BD6D00", "#FC5E00", "#F79500", "#FFC88A",
            "#6A4F2A", "#FF8C68", "#F6FF40", "#FFE36E", "#FFBE55", "#FC874F", "#C69752", "#FAFAFF",
        ],
    },
    TerminalPalette {
        id: "Idle Toes",
        name: "Idle Toes",
        primary: false,
        foreground: "#FFFFFF",
        background: "#323232",
        cursor: "#FFFFFF",
        indexed: [
            "#323232", "#D25252", "#7FE173", "#FFC66D", "#4099FF", "#F680FF", "#BED6FF", "#EEEEEC",
            "#535353", "#F07070", "#9DFF91", "#FFE48B", "#5EB7F7", "#FF9DFF", "#DCF4FF", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Ir Black",
        name: "Ir Black",
        primary: false,
        foreground: "#EEEEEE",
        background: "#000000",
        cursor: "#FFA560",
        indexed: [
            "#4E4E4E", "#FF6C60", "#A8FF60", "#FFFFB6", "#69CBFE", "#FF73FD", "#C6C5FE", "#EEEEEE",
            "#7C7C7C", "#FFB6B0", "#CEFFAC", "#FFFFCB", "#B5DCFE", "#FF9CFE", "#DFDFFE", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Jackie Brown",
        name: "Jackie Brown",
        primary: false,
        foreground: "#FFCC2F",
        background: "#2C1D16",
        cursor: "#FFCC2F",
        indexed: [
            "#2C1D16", "#EF5734", "#2BAF2B", "#BEBF00", "#246EB2", "#D05EC1", "#00ACEE", "#BFBFBF",
            "#666666", "#E50000", "#86A93E", "#E5E500", "#0000FF", "#E500E5", "#00E5E5", "#E5E5E5",
        ],
    },
    TerminalPalette {
        id: "Japanesque",
        name: "Japanesque",
        primary: false,
        foreground: "#F7F6EC",
        background: "#1E1E1E",
        cursor: "#F7F6EC",
        indexed: [
            "#343935", "#CF3F61", "#7BB75B", "#E9B32A", "#4C9AD4", "#A57FC4", "#389AAD", "#FAFAF6",
            "#595B59", "#D18FA6", "#767F2C", "#78592F", "#135979", "#604291", "#76BBCA", "#B2B5AE",
        ],
    },
    TerminalPalette {
        id: "Jellybeans",
        name: "Jellybeans",
        primary: false,
        foreground: "#DEDEDE",
        background: "#121212",
        cursor: "#DEDEDE",
        indexed: [
            "#929292", "#E27373", "#94B979", "#FFBA7B", "#97BEDC", "#E1C0FA", "#00988E", "#DEDEDE",
            "#BDBDBD", "#FFA1A1", "#BDDEAB", "#FFDCA0", "#B1D8F6", "#FBDAFF", "#1AB2A8", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Jup",
        name: "Jup",
        primary: false,
        foreground: "#23476A",
        background: "#758480",
        cursor: "#23476A",
        indexed: [
            "#000000", "#DD006F", "#6FDD00", "#DD6F00", "#006FDD", "#6F00DD", "#00DD6F", "#F2F2F2",
            "#7D7D7D", "#FF74B9", "#B9FF74", "#FFB974", "#74B9FF", "#B974FF", "#74FFB9", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Kanagawa",
        name: "Kanagawa",
        primary: false,
        foreground: "#DCD7BA",
        background: "#1F1F28",
        cursor: "#DCD7BA",
        indexed: [
            "#090618", "#C34043", "#76946A", "#C0A36E", "#7E9CD8", "#957FB8", "#6A9589", "#DCD7BA",
            "#727169", "#E82424", "#98BB6C", "#E6C384", "#7FB4CA", "#938AA9", "#7AA89F", "#C8C093",
        ],
    },
    TerminalPalette {
        id: "Kibble",
        name: "Kibble",
        primary: false,
        foreground: "#F7F7F7",
        background: "#0E100A",
        cursor: "#F7F7F7",
        indexed: [
            "#4D4D4D", "#C70031", "#29CF13", "#D8E30E", "#3449D1", "#8400FF", "#0798AB", "#E2D1E3",
            "#5A5A5A", "#F01578", "#6CE05C", "#F3F79E", "#97A4F7", "#C495F0", "#68F2E0", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Kokuban",
        name: "Kokuban",
        primary: false,
        foreground: "#D8E2D7",
        background: "#0D4A08",
        cursor: "#D8E2D7",
        indexed: [
            "#2E8744", "#D84E4C", "#95DA5A", "#D6E264", "#4B9ED7", "#945FC5", "#D89B25", "#D8E2D7",
            "#34934F", "#FF4F59", "#AFF56A", "#FCFF75", "#57AEFF", "#AE63E9", "#FFAA2B", "#FFFEFE",
        ],
    },
    TerminalPalette {
        id: "Laserwave",
        name: "Laserwave",
        primary: false,
        foreground: "#E0E0E0",
        background: "#1F1926",
        cursor: "#C7C7C7",
        indexed: [
            "#39243A", "#EB64B9", "#AFD686", "#FEAE87", "#40B4C4", "#B381C5", "#215969", "#91889B",
            "#716485", "#FC2377", "#50FA7B", "#FFE261", "#74DFC4", "#6D75E0", "#B4DCE7", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Later This Evening",
        name: "Later This Evening",
        primary: false,
        foreground: "#959595",
        background: "#222222",
        cursor: "#959595",
        indexed: [
            "#2B2B2B", "#D45A60", "#AFBA67", "#E5D289", "#A0BAD6", "#C092D6", "#91BFB7", "#3C3D3D",
            "#454747", "#D3232F", "#AABB39", "#E5BE39", "#6699D6", "#AB53D6", "#5FC0AE", "#C1C2C2",
        ],
    },
    TerminalPalette {
        id: "Lavandula",
        name: "Lavandula",
        primary: false,
        foreground: "#736E7D",
        background: "#050014",
        cursor: "#736E7D",
        indexed: [
            "#230046", "#7D1625", "#337E6F", "#7F6F49", "#4F4A7F", "#5A3F7F", "#58777F", "#736E7D",
            "#372D46", "#E05167", "#52E0C4", "#E0C386", "#8E87E0", "#A776E0", "#9AD4E0", "#8C91FA",
        ],
    },
    TerminalPalette {
        id: "linux",
        name: "Linux",
        primary: false,
        foreground: "#aaaaaa",
        background: "#000000",
        cursor: "#aaaaaa",
        indexed: [
            "#000000", "#aa0000", "#00aa00", "#aa5500", "#0000aa", "#aa00aa", "#00aaaa", "#aaaaaa",
            "#555555", "#ff5555", "#55ff55", "#ffff55", "#5555ff", "#ff55ff", "#55ffff", "#ffffff",
        ],
    },
    TerminalPalette {
        id: "Liquid Carbon",
        name: "Liquid Carbon",
        primary: false,
        foreground: "#AFC2C2",
        background: "#303030",
        cursor: "#AFC2C2",
        indexed: [
            "#000000", "#FF3030", "#559A70", "#CCAC00", "#0099CC", "#CC69C8", "#7AC4CC", "#BCCCCC",
            "#000000", "#FF3030", "#559A70", "#CCAC00", "#0099CC", "#CC69C8", "#7AC4CC", "#BCCCCC",
        ],
    },
    TerminalPalette {
        id: "Liquid Carbon Transparent",
        name: "Liquid Carbon Transparent",
        primary: false,
        foreground: "#AFC2C2",
        background: "#000000",
        cursor: "#AFC2C2",
        indexed: [
            "#000000", "#FF3030", "#559A70", "#CCAC00", "#0099CC", "#CC69C8", "#7AC4CC", "#BCCCCC",
            "#000000", "#FF3030", "#559A70", "#CCAC00", "#0099CC", "#CC69C8", "#7AC4CC", "#BCCCCC",
        ],
    },
    TerminalPalette {
        id: "Lunaria",
        name: "Lunaria",
        primary: false,
        foreground: "#CACED8",
        background: "#36464E",
        cursor: "#CACED8",
        indexed: [
            "#36464E", "#846560", "#809984", "#A79A79", "#555673", "#866C83", "#7E98B4", "#CACED8",
            "#404F56", "#BB928B", "#BFDCC2", "#F1DFB6", "#777798", "#BF9DB9", "#BDDCFF", "#DFE2ED",
        ],
    },
    TerminalPalette {
        id: "Lunaria Eclipse",
        name: "Lunaria Eclipse",
        primary: false,
        foreground: "#C9CDD7",
        background: "#323F46",
        cursor: "#C9CDD7",
        indexed: [
            "#323F46", "#83615B", "#7F9781", "#A69875", "#53516F", "#856880", "#7D96B2", "#C9CDD7",
            "#3D4950", "#BA9088", "#BEDBC1", "#F1DFB4", "#767495", "#BE9CB8", "#BCDBFF", "#DFE2ED",
        ],
    },
    TerminalPalette {
        id: "Maia",
        name: "Maia",
        primary: false,
        foreground: "#BDC3C7",
        background: "#31363B",
        cursor: "#BDC3C7",
        indexed: [
            "#232423", "#BA2922", "#7E807E", "#4C4F4D", "#16A085", "#43746A", "#00CCCC", "#E0E0E0",
            "#282928", "#CC372C", "#8D8F8D", "#4E524F", "#13BF9D", "#487D72", "#00D1D1", "#E8E8E8",
        ],
    },
    TerminalPalette {
        id: "Man Page",
        name: "Man Page",
        primary: false,
        foreground: "#000000",
        background: "#FEF49C",
        cursor: "#000000",
        indexed: [
            "#000000", "#CC0000", "#00A600", "#999900", "#0000B2", "#B200B2", "#00A6B2", "#CCCCCC",
            "#666666", "#E50000", "#00D900", "#E5E500", "#0000FF", "#E500E5", "#00E5E5", "#E5E5E5",
        ],
    },
    TerminalPalette {
        id: "Mar",
        name: "Mar",
        primary: false,
        foreground: "#23476A",
        background: "#FFFFFF",
        cursor: "#23476A",
        indexed: [
            "#000000", "#B5407B", "#7BB540", "#B57B40", "#407BB5", "#7B40B5", "#40B57B", "#F8F8F8",
            "#737373", "#CD73A0", "#A0CD73", "#CDA073", "#73A0CD", "#A073CD", "#73CDA0", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Material",
        name: "Material",
        primary: false,
        foreground: "#C3C7D1",
        background: "#1E282C",
        cursor: "#657B83",
        indexed: [
            "#073641", "#EB606B", "#C3E88D", "#F7EB95", "#80CBC3", "#FF2490", "#AEDDFF", "#FFFFFF",
            "#002B36", "#EB606B", "#C3E88D", "#F7EB95", "#7DC6BF", "#6C71C3", "#34434D", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Mathias",
        name: "Mathias",
        primary: false,
        foreground: "#BBBBBB",
        background: "#000000",
        cursor: "#BBBBBB",
        indexed: [
            "#000000", "#E52222", "#A6E32D", "#FC951E", "#C48DFF", "#FA2573", "#67D9F0", "#F2F2F2",
            "#555555", "#FF5555", "#55FF55", "#FFFF55", "#5555FF", "#FF55FF", "#55FFFF", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Medallion",
        name: "Medallion",
        primary: false,
        foreground: "#CAC296",
        background: "#1D1908",
        cursor: "#CAC296",
        indexed: [
            "#000000", "#B64C00", "#7C8B16", "#D3BD26", "#616BB0", "#8C5A90", "#916C25", "#CAC29A",
            "#5E5219", "#FF9149", "#B2CA3B", "#FFE54A", "#ACB8FF", "#FFA0FF", "#FFBC51", "#FED698",
        ],
    },
    TerminalPalette {
        id: "Misterioso",
        name: "Misterioso",
        primary: false,
        foreground: "#E1E1E0",
        background: "#2D3743",
        cursor: "#E1E1E0",
        indexed: [
            "#000000", "#FF4242", "#74AF68", "#FFAD29", "#338F86", "#9414E6", "#23D7D7", "#E1E1E0",
            "#555555", "#FF3242", "#74CD68", "#FFB929", "#23D7D7", "#FF37FF", "#00EDE1", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Molokai",
        name: "Molokai",
        primary: false,
        foreground: "#BBBBBB",
        background: "#1B1D1E",
        cursor: "#BBBBBB",
        indexed: [
            "#1B1D1E", "#7325FA", "#23E298", "#60D4DF", "#D08010", "#FF0087", "#D0A843", "#BBBBBB",
            "#555555", "#9D66F6", "#5FE0B1", "#6DF2FF", "#FFAF00", "#FF87AF", "#FFCE51", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Mona Lisa",
        name: "Mona Lisa",
        primary: false,
        foreground: "#F7D66A",
        background: "#120B0D",
        cursor: "#F7D66A",
        indexed: [
            "#351B0E", "#9B291C", "#636232", "#C36E28", "#515C5D", "#9B1D29", "#588056", "#F7D75C",
            "#874228", "#FF4331", "#B4B264", "#FF9566", "#9EB2B4", "#FF5B6A", "#8ACD8F", "#FFE598",
        ],
    },
    TerminalPalette {
        id: "Mono Amber",
        name: "Mono Amber",
        primary: false,
        foreground: "#FF9400",
        background: "#2B1900",
        cursor: "#FF9400",
        indexed: [
            "#402500", "#FF9400", "#FF9400", "#FF9400", "#FF9400", "#FF9400", "#FF9400", "#FF9400",
            "#FF9400", "#FF9400", "#FF9400", "#FF9400", "#FF9400", "#FF9400", "#FF9400", "#FF9400",
        ],
    },
    TerminalPalette {
        id: "Mono Cyan",
        name: "Mono Cyan",
        primary: false,
        foreground: "#00CCFF",
        background: "#00222B",
        cursor: "#00CCFF",
        indexed: [
            "#003340", "#00CCFF", "#00CCFF", "#00CCFF", "#00CCFF", "#00CCFF", "#00CCFF", "#00CCFF",
            "#00CCFF", "#00CCFF", "#00CCFF", "#00CCFF", "#00CCFF", "#00CCFF", "#00CCFF", "#00CCFF",
        ],
    },
    TerminalPalette {
        id: "Mono Green",
        name: "Mono Green",
        primary: false,
        foreground: "#0BFF00",
        background: "#022B00",
        cursor: "#0BFF00",
        indexed: [
            "#034000", "#0BFF00", "#0BFF00", "#0BFF00", "#0BFF00", "#0BFF00", "#0BFF00", "#0BFF00",
            "#0BFF00", "#0BFF00", "#0BFF00", "#0BFF00", "#0BFF00", "#0BFF00", "#0BFF00", "#0BFF00",
        ],
    },
    TerminalPalette {
        id: "Mono Red",
        name: "Mono Red",
        primary: false,
        foreground: "#FF3600",
        background: "#2B0C00",
        cursor: "#FF3600",
        indexed: [
            "#401200", "#FF3600", "#FF3600", "#FF3600", "#FF3600", "#FF3600", "#FF3600", "#FF3600",
            "#FF3600", "#FF3600", "#FF3600", "#FF3600", "#FF3600", "#FF3600", "#FF3600", "#FF3600",
        ],
    },
    TerminalPalette {
        id: "Mono White",
        name: "Mono White",
        primary: false,
        foreground: "#FAFAFA",
        background: "#262626",
        cursor: "#FAFAFA",
        indexed: [
            "#3B3B3B", "#FAFAFA", "#FAFAFA", "#FAFAFA", "#FAFAFA", "#FAFAFA", "#FAFAFA", "#FAFAFA",
            "#FAFAFA", "#FAFAFA", "#FAFAFA", "#FAFAFA", "#FAFAFA", "#FAFAFA", "#FAFAFA", "#FAFAFA",
        ],
    },
    TerminalPalette {
        id: "Mono Yellow",
        name: "Mono Yellow",
        primary: false,
        foreground: "#FFD300",
        background: "#2B2400",
        cursor: "#FFD300",
        indexed: [
            "#403500", "#FFD300", "#FFD300", "#FFD300", "#FFD300", "#FFD300", "#FFD300", "#FFD300",
            "#FFD300", "#FFD300", "#FFD300", "#FFD300", "#FFD300", "#FFD300", "#FFD300", "#FFD300",
        ],
    },
    TerminalPalette {
        id: "Monokai Dark",
        name: "Monokai Dark",
        primary: true,
        foreground: "#F8F8F2",
        background: "#272822",
        cursor: "#F8F8F2",
        indexed: [
            "#75715E", "#F92672", "#A6E22E", "#F4BF75", "#66D9EF", "#AE81FF", "#2AA198", "#F9F8F5",
            "#272822", "#F92672", "#A6E22E", "#F4BF75", "#66D9EF", "#AE81FF", "#2AA198", "#F8F8F2",
        ],
    },
    TerminalPalette {
        id: "Monokai Pro",
        name: "Monokai Pro",
        primary: false,
        foreground: "#FDF9F3",
        background: "#363537",
        cursor: "#FDF9F3",
        indexed: [
            "#363537", "#FF6188", "#A9DC76", "#FFD866", "#FC9867", "#AB9DF2", "#78DCE8", "#FDF9F3",
            "#908E8F", "#FF6188", "#A9DC76", "#FFD866", "#FC9867", "#AB9DF2", "#78DCE8", "#FDF9F3",
        ],
    },
    TerminalPalette {
        id: "Monokai Pro Ristretto",
        name: "Monokai Pro Ristretto",
        primary: false,
        foreground: "#FBF2F3",
        background: "#3E3838",
        cursor: "#FBF2F3",
        indexed: [
            "#3E3838", "#DF7484", "#BBD87E", "#EDCE73", "#DC9373", "#A9AAE9", "#A4D7CC", "#FBF2F3",
            "#70696A", "#DF7484", "#BBD87E", "#EDCE73", "#DC9373", "#A9AAE9", "#A4D7CC", "#FBF2F3",
        ],
    },
    TerminalPalette {
        id: "Monokai Soda",
        name: "Monokai Soda",
        primary: false,
        foreground: "#C4C5B5",
        background: "#1A1A1A",
        cursor: "#C4C5B5",
        indexed: [
            "#1A1A1A", "#F4005F", "#98E024", "#FA8419", "#9D65FF", "#F4005F", "#58D1EB", "#C4C5B5",
            "#625E4C", "#F4005F", "#98E024", "#E0D561", "#9D65FF", "#F4005F", "#58D1EB", "#F6F6EF",
        ],
    },
    TerminalPalette {
        id: "Moonfly",
        name: "Moonfly",
        primary: false,
        foreground: "#BDBDBD",
        background: "#080808",
        cursor: "#9E9E9E",
        indexed: [
            "#323437", "#FF5454", "#8CC85F", "#E3C78A", "#80A0FF", "#CF87E8", "#79DAC8", "#C6C6C6",
            "#949494", "#FF5189", "#36C692", "#C2C292", "#74B2FF", "#AE81FF", "#85DC85", "#E4E4E4",
        ],
    },
    TerminalPalette {
        id: "Morada",
        name: "Morada",
        primary: false,
        foreground: "#FFFFFF",
        background: "#211F46",
        cursor: "#FFFFFF",
        indexed: [
            "#040404", "#0F49C4", "#48B117", "#E87324", "#BC0116", "#665B93", "#70A699", "#F5DCBE",
            "#4F7CBF", "#1C96C7", "#3BFF6F", "#EFC31C", "#FB605B", "#975B5A", "#1EFF8E", "#F6F5FB",
        ],
    },
    TerminalPalette {
        id: "N0Tch2K",
        name: "N0Tch2K",
        primary: false,
        foreground: "#A0A0A0",
        background: "#222222",
        cursor: "#A0A0A0",
        indexed: [
            "#383838", "#A95551", "#666666", "#A98051", "#657D3E", "#767676", "#C9C9C9", "#D0B8A3",
            "#474747", "#A97775", "#8C8C8C", "#A99175", "#98BD5E", "#A3A3A3", "#DCDCDC", "#D8C8BB",
        ],
    },
    TerminalPalette {
        id: "Neon Night",
        name: "Neon Night",
        primary: false,
        foreground: "#C7C8FF",
        background: "#20242D",
        cursor: "#C7C8FF",
        indexed: [
            "#20242D", "#FF8E8E", "#7EFDD0", "#FCAD3F", "#69B4F9", "#DD92F6", "#8CE8FF", "#C9CCCD",
            "#20242D", "#FF8E8E", "#7EFDD0", "#FCAD3F", "#69B4F9", "#DD92F6", "#8CE8FF", "#C9CCCD",
        ],
    },
    TerminalPalette {
        id: "Neopolitan",
        name: "Neopolitan",
        primary: false,
        foreground: "#FFFFFF",
        background: "#271F19",
        cursor: "#FFFFFF",
        indexed: [
            "#000000", "#800000", "#61CE3C", "#FBDE2D", "#253B76", "#FF0080", "#8DA6CE", "#F8F8F8",
            "#000000", "#800000", "#61CE3C", "#FBDE2D", "#253B76", "#FF0080", "#8DA6CE", "#F8F8F8",
        ],
    },
    TerminalPalette {
        id: "Nep",
        name: "Nep",
        primary: false,
        foreground: "#23476A",
        background: "#758480",
        cursor: "#23476A",
        indexed: [
            "#000000", "#DD6F00", "#00DD6F", "#6FDD00", "#6F00DD", "#DD006F", "#006FDD", "#F2F2F2",
            "#7D7D7D", "#FFB974", "#74FFB9", "#B9FF74", "#B974FF", "#FF74B9", "#74B9FF", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Neutron",
        name: "Neutron",
        primary: false,
        foreground: "#E6E8EF",
        background: "#1C1E22",
        cursor: "#E6E8EF",
        indexed: [
            "#23252B", "#B54036", "#5AB977", "#DEB566", "#6A7C93", "#A4799D", "#3F94A8", "#E6E8EF",
            "#23252B", "#B54036", "#5AB977", "#DEB566", "#6A7C93", "#A4799D", "#3F94A8", "#EBEDF2",
        ],
    },
    TerminalPalette {
        id: "Night Owl",
        name: "Night Owl",
        primary: false,
        foreground: "#D6DEEB",
        background: "#011627",
        cursor: "#D6DEEB",
        indexed: [
            "#011627", "#EF5350", "#22DA6E", "#ADDB67", "#82AAFF", "#C792EA", "#21C7A8", "#FFFFFF",
            "#575656", "#EF5350", "#22DA6E", "#FFEB95", "#82AAFF", "#C792EA", "#7FDBCA", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Nightfly",
        name: "Nightfly",
        primary: false,
        foreground: "#BDC1C6",
        background: "#011627",
        cursor: "#9CA1AA",
        indexed: [
            "#1D3B53", "#FC514E", "#A1CD5E", "#E3D18A", "#82AAFF", "#C792EA", "#7FDBCA", "#A1AAB8",
            "#7C8F8F", "#FF5874", "#21C7A8", "#ECC48D", "#82AAFF", "#AE81FF", "#7FDBCA", "#D6DEEB",
        ],
    },
    TerminalPalette {
        id: "Nightlion V1",
        name: "Nightlion V1",
        primary: false,
        foreground: "#BBBBBB",
        background: "#000000",
        cursor: "#BBBBBB",
        indexed: [
            "#4C4C4C", "#BB0000", "#5FDE8F", "#F3F167", "#276BD8", "#BB00BB", "#00DADF", "#BBBBBB",
            "#555555", "#FF5555", "#55FF55", "#FFFF55", "#5555FF", "#FF55FF", "#55FFFF", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Nightlion V2",
        name: "Nightlion V2",
        primary: false,
        foreground: "#BBBBBB",
        background: "#171717",
        cursor: "#BBBBBB",
        indexed: [
            "#4C4C4C", "#BB0000", "#04F623", "#F3F167", "#64D0F0", "#CE6FDB", "#00DADF", "#BBBBBB",
            "#555555", "#FF5555", "#7DF71D", "#FFFF55", "#62CBE8", "#FF9BF5", "#00CCD8", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Nighty",
        name: "Nighty",
        primary: false,
        foreground: "#DFDFDF",
        background: "#2F2F2F",
        cursor: "#DFDFDF",
        indexed: [
            "#373D48", "#9B3E46", "#095B32", "#808020", "#1D3E6F", "#823065", "#3A7458", "#828282",
            "#5C6370", "#D0555F", "#119955", "#DFE048", "#4674B8", "#ED86C9", "#70D2A4", "#DFDFDF",
        ],
    },
    TerminalPalette {
        id: "nord",
        name: "Nord",
        primary: true,
        foreground: "#d8dee9",
        background: "#2e3440",
        cursor: "#d8dee9",
        indexed: [
            "#3b4252", "#bf616a", "#a3be8c", "#ebcb8b", "#81a1c1", "#b48ead", "#88c0d0", "#e5e9f0",
            "#4c566a", "#bf616a", "#a3be8c", "#ebcb8b", "#81a1c1", "#b48ead", "#8fbcbb", "#eceff4",
        ],
    },
    TerminalPalette {
        id: "Novel",
        name: "Novel",
        primary: false,
        foreground: "#3B2322",
        background: "#DFDBC3",
        cursor: "#3B2322",
        indexed: [
            "#000000", "#CC0000", "#009600", "#D06B00", "#0000CC", "#CC00CC", "#0087CC", "#CCCCCC",
            "#808080", "#CC0000", "#009600", "#D06B00", "#0000CC", "#CC00CC", "#0087CC", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Obsidian",
        name: "Obsidian",
        primary: false,
        foreground: "#CDCDCD",
        background: "#283033",
        cursor: "#CDCDCD",
        indexed: [
            "#000000", "#A60001", "#00BB00", "#FECD22", "#3A9BDB", "#BB00BB", "#00BBBB", "#BBBBBB",
            "#555555", "#FF0003", "#93C863", "#FEF874", "#A1D7FF", "#FF55FF", "#55FFFF", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Ocean Dark",
        name: "Ocean Dark",
        primary: false,
        foreground: "#979CAC",
        background: "#1C1F27",
        cursor: "#979CAC",
        indexed: [
            "#4F4F4F", "#AF4B57", "#AFD383", "#E5C079", "#7D90A4", "#A4799D", "#85A6A5", "#EEEDEE",
            "#7B7B7B", "#AF4B57", "#CEFFAB", "#FFFECC", "#B5DCFE", "#FB9BFE", "#DFDFFD", "#FEFFFE",
        ],
    },
    TerminalPalette {
        id: "Oceanic Next",
        name: "Oceanic Next",
        primary: false,
        foreground: "#B3B8C3",
        background: "#121B21",
        cursor: "#B3B8C3",
        indexed: [
            "#121C21", "#E44754", "#89BD82", "#F7BD51", "#5486C0", "#B77EB8", "#50A5A4", "#FFFFFF",
            "#52606B", "#E44754", "#89BD82", "#F7BD51", "#5486C0", "#B77EB8", "#50A5A4", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Ollie",
        name: "Ollie",
        primary: false,
        foreground: "#8A8DAE",
        background: "#222125",
        cursor: "#8A8DAE",
        indexed: [
            "#000000", "#AC2E31", "#31AC61", "#AC4300", "#2D57AC", "#B08528", "#1FA6AC", "#8A8EAC",
            "#5B3725", "#FF3D48", "#3BFF99", "#FF5E1E", "#4488FF", "#FFC21D", "#1FFAFF", "#5B6EA7",
        ],
    },
    TerminalPalette {
        id: "Omni",
        name: "Omni",
        primary: false,
        foreground: "#ABB2BF",
        background: "#191622",
        cursor: "#ABB2BF",
        indexed: [
            "#191622", "#E96379", "#67E480", "#E89E64", "#78D1E1", "#988BC7", "#FF79C6", "#ABB2BF",
            "#000000", "#E96379", "#67E480", "#E89E64", "#78D1E1", "#988BC7", "#FF79C6", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "One",
        name: "One",
        primary: false,
        foreground: "#5C6370",
        background: "#1E2127",
        cursor: "#5C6370",
        indexed: [
            "#000000", "#E06C75", "#98C379", "#D19A66", "#61AFEF", "#C678DD", "#56B6C2", "#ABB2BF",
            "#5C6370", "#E06C75", "#98C379", "#D19A66", "#61AFEF", "#C678DD", "#56B6C2", "#FFFEFE",
        ],
    },
    TerminalPalette {
        id: "One Half Black",
        name: "One Half Black",
        primary: false,
        foreground: "#DCDFE4",
        background: "#000000",
        cursor: "#DCDFE4",
        indexed: [
            "#282C34", "#E06C75", "#98C379", "#E5C07B", "#61AFEF", "#C678DD", "#56B6C2", "#DCDFE4",
            "#282C34", "#E06C75", "#98C379", "#E5C07B", "#61AFEF", "#C678DD", "#56B6C2", "#DCDFE4",
        ],
    },
    TerminalPalette {
        id: "Oxocarbon Dark",
        name: "Oxocarbon Dark",
        primary: false,
        foreground: "#FFFFFF",
        background: "#161616",
        cursor: "#6F6F6F",
        indexed: [
            "#262626", "#EE5396", "#42BE65", "#FFE97B", "#33B1FF", "#FF7EB6", "#3DDBD9", "#DDE1E6",
            "#393939", "#EE5396", "#42BE65", "#FFE97B", "#33B1FF", "#FF7EB6", "#3DDBD9", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Palenight",
        name: "Palenight",
        primary: false,
        foreground: "#BFC7D5",
        background: "#292D3E",
        cursor: "#BFC7D5",
        indexed: [
            "#292D3E", "#F07178", "#C3E88D", "#FFCB6B", "#82AAFF", "#C792EA", "#60ADEC", "#ABB2BF",
            "#959DCB", "#F07178", "#C3E88D", "#FF5572", "#82AAFF", "#FFCB6B", "#676E95", "#FFFEFE",
        ],
    },
    TerminalPalette {
        id: "Pali",
        name: "Pali",
        primary: false,
        foreground: "#D9E6F2",
        background: "#232E37",
        cursor: "#D9E6F2",
        indexed: [
            "#0A0A0A", "#AB8F74", "#74AB8F", "#8FAB74", "#8F74AB", "#AB748F", "#748FAB", "#F2F2F2",
            "#5D5D5D", "#FF1D62", "#9CC3AF", "#FFD00A", "#AF9CC3", "#FF1D62", "#4BB8FD", "#A020F0",
        ],
    },
    TerminalPalette {
        id: "Panda",
        name: "Panda",
        primary: false,
        foreground: "#F0F0F0",
        background: "#1D1E20",
        cursor: "#F0F0F0",
        indexed: [
            "#1F1F20", "#FB055A", "#26FFD4", "#FDAA5A", "#5C9FFF", "#FC59A6", "#26FFD4", "#F0F0F0",
            "#5C6370", "#FB055A", "#26FFD4", "#FEBE7E", "#55ADFF", "#FD95D0", "#26FFD4", "#F0F0F0",
        ],
    },
    TerminalPalette {
        id: "Papercolor",
        name: "Papercolor",
        primary: false,
        foreground: "#D0D0D0",
        background: "#1C1C1C",
        cursor: "#D0D0D0",
        indexed: [
            "#1C1C1C", "#AF005F", "#5FAF00", "#D7AF5F", "#5FAFD7", "#808080", "#D7875F", "#D0D0D0",
            "#585858", "#5FAF5F", "#AFD700", "#AF87D7", "#FFAF00", "#FF5FAF", "#00AFAF", "#5F8787",
        ],
    },
    TerminalPalette {
        id: "Paraiso Dark",
        name: "Paraiso Dark",
        primary: false,
        foreground: "#A39E9B",
        background: "#2F1E2E",
        cursor: "#A39E9B",
        indexed: [
            "#2F1E2E", "#EF6155", "#48B685", "#FEC418", "#06B6EF", "#815BA4", "#5BC4BF", "#A39E9B",
            "#776E71", "#EF6155", "#48B685", "#FEC418", "#06B6EF", "#815BA4", "#5BC4BF", "#E7E9DB",
        ],
    },
    TerminalPalette {
        id: "Paul Millr",
        name: "Paul Millr",
        primary: false,
        foreground: "#F2F2F2",
        background: "#000000",
        cursor: "#F2F2F2",
        indexed: [
            "#2A2A2A", "#FF0000", "#79FF0F", "#D3BF00", "#396BD7", "#B449BE", "#66CCFF", "#BBBBBB",
            "#666666", "#FF0080", "#66FF66", "#F3D64E", "#709AED", "#DB67E6", "#7ADFF2", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Pencil",
        name: "Pencil",
        primary: false,
        foreground: "#F1F1F1",
        background: "#212121",
        cursor: "#F1F1F1",
        indexed: [
            "#212121", "#C30771", "#10A778", "#A89C14", "#008EC4", "#523C79", "#20A5BA", "#D9D9D9",
            "#424242", "#FB007A", "#5FD7AF", "#F3E430", "#20BBFC", "#6855DE", "#4FB8CC", "#F1F1F1",
        ],
    },
    TerminalPalette {
        id: "Peppermint",
        name: "Peppermint",
        primary: false,
        foreground: "#C7C7C7",
        background: "#000000",
        cursor: "#BBBBBB",
        indexed: [
            "#353535", "#E64569", "#89D287", "#DAB752", "#439ECF", "#D961DC", "#64AAAF", "#B3B3B3",
            "#535353", "#E4859A", "#A2CCA1", "#E1E387", "#6FBBE2", "#E586E7", "#96DCDA", "#DEDEDE",
        ],
    },
    TerminalPalette {
        id: "Pixiefloss",
        name: "Pixiefloss",
        primary: false,
        foreground: "#D1CAE8",
        background: "#241F33",
        cursor: "#D1CAE8",
        indexed: [
            "#2F2942", "#FF857F", "#48B685", "#E6C000", "#AE81FF", "#EF6155", "#C2FFDF", "#F8F8F2",
            "#75507B", "#F1568E", "#5ADBA2", "#D5A425", "#C5A3FF", "#EF6155", "#C2FFFF", "#F8F8F0",
        ],
    },
    TerminalPalette {
        id: "Pnevma",
        name: "Pnevma",
        primary: false,
        foreground: "#D0D0D0",
        background: "#1C1C1C",
        cursor: "#D0D0D0",
        indexed: [
            "#2F2E2D", "#A36666", "#90A57D", "#D7AF87", "#7FA5BD", "#C79EC4", "#8ADBB4", "#D0D0D0",
            "#4A4845", "#D78787", "#AFBEA2", "#E4C9AF", "#A1BDCE", "#D7BEDA", "#B1E7DD", "#EFEFEF",
        ],
    },
    TerminalPalette {
        id: "Powershell",
        name: "Powershell",
        primary: false,
        foreground: "#F6F6F7",
        background: "#052454",
        cursor: "#F6F6F7",
        indexed: [
            "#000000", "#7E0008", "#098003", "#C4A000", "#010083", "#D33682", "#0E807F", "#7F7C7F",
            "#808080", "#EF2929", "#1CFE3C", "#FEFE45", "#268AD2", "#FE13FA", "#29FFFE", "#C2C1C3",
        ],
    },
    TerminalPalette {
        id: "Predawn",
        name: "Predawn",
        primary: false,
        foreground: "#F1F1F1",
        background: "#282828",
        cursor: "#F1F1F1",
        indexed: [
            "#F18260", "#B51A20", "#A6CC75", "#FED33A", "#81B2B1", "#EB6C4E", "#81B2B1", "#EAEAEA",
            "#666666", "#FF000B", "#C4EE94", "#E8E06D", "#A5EBEA", "#EF8A50", "#A5EBEA", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Pro",
        name: "Pro",
        primary: false,
        foreground: "#F2F2F2",
        background: "#000000",
        cursor: "#F2F2F2",
        indexed: [
            "#000000", "#990000", "#00A600", "#999900", "#2009DB", "#B200B2", "#00A6B2", "#BFBFBF",
            "#666666", "#E50000", "#00D900", "#E5E500", "#0000FF", "#E500E5", "#00E5E5", "#E5E5E5",
        ],
    },
    TerminalPalette {
        id: "Purple People Eater",
        name: "Purple People Eater",
        primary: false,
        foreground: "#C9D1D9",
        background: "#161B22",
        cursor: "#C9D1D9",
        indexed: [
            "#0D1117", "#E34C26", "#238636", "#ED9A51", "#A5D6FF", "#6EB0E8", "#C09AEB", "#C9D1D9",
            "#0D1117", "#FF7B72", "#3BAB4A", "#FFA657", "#A5D6FF", "#79C0FF", "#B694DF", "#C9D1D9",
        ],
    },
    TerminalPalette {
        id: "Red Alert",
        name: "Red Alert",
        primary: false,
        foreground: "#FFFFFF",
        background: "#762423",
        cursor: "#FFFFFF",
        indexed: [
            "#000000", "#D62E4E", "#71BE6B", "#BEB86B", "#489BEE", "#E979D7", "#6BBEB8", "#D6D6D6",
            "#262626", "#E02553", "#AFF08C", "#DFDDB7", "#65AAF1", "#DDB7DF", "#B7DFDD", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Red Sands",
        name: "Red Sands",
        primary: false,
        foreground: "#D7C9A7",
        background: "#7A251E",
        cursor: "#D7C9A7",
        indexed: [
            "#000000", "#FF3F00", "#00BB00", "#E7B000", "#0072FF", "#BB00BB", "#00BBBB", "#BBBBBB",
            "#555555", "#BB0000", "#00BB00", "#E7B000", "#0072AE", "#FF55FF", "#55FFFF", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Relaxed",
        name: "Relaxed",
        primary: false,
        foreground: "#D9D9D9",
        background: "#353A44",
        cursor: "#D9D9D9",
        indexed: [
            "#151515", "#BC5653", "#909D63", "#EBC17A", "#6A8799", "#B06698", "#C9DFFF", "#D9D9D9",
            "#636363", "#BC5653", "#A0AC77", "#EBC17A", "#7EAAC7", "#B06698", "#ACBBD0", "#F7F7F7",
        ],
    },
    TerminalPalette {
        id: "Rippedcasts",
        name: "Rippedcasts",
        primary: false,
        foreground: "#FFFFFF",
        background: "#2B2B2B",
        cursor: "#FFFFFF",
        indexed: [
            "#000000", "#CDAF95", "#A8FF60", "#BFBB1F", "#75A5B0", "#FF73FD", "#5A647E", "#BFBFBF",
            "#666666", "#EECBAD", "#BCEE68", "#E5E500", "#86BDC9", "#E500E5", "#8C9BC4", "#E5E5E5",
        ],
    },
    TerminalPalette {
        id: "Rosé Pine",
        name: "Rosé Pine",
        primary: true,
        foreground: "#E0DEF4",
        background: "#191724",
        cursor: "#E0DEF4",
        indexed: [
            "#26233A", "#EB6F92", "#9CCFD8", "#F6C177", "#31748F", "#C4A7E7", "#EBBCBA", "#E0DEF4",
            "#6E6A86", "#EB6F92", "#9CCFD8", "#F6C177", "#31748F", "#C4A7E7", "#EBBCBA", "#E0DEF4",
        ],
    },
    TerminalPalette {
        id: "Rosé Pine Dawn",
        name: "Rosé Pine Dawn",
        primary: false,
        foreground: "#575279",
        background: "#FAF4ED",
        cursor: "#575279",
        indexed: [
            "#F2E9E1", "#B4637A", "#56949F", "#EA9D34", "#286983", "#907AA9", "#D7827E", "#575279",
            "#9893A5", "#B4637A", "#56949F", "#EA9D34", "#286983", "#907AA9", "#D7827E", "#575279",
        ],
    },
    TerminalPalette {
        id: "Rosé Pine Moon",
        name: "Rosé Pine Moon",
        primary: false,
        foreground: "#E0DEF4",
        background: "#232136",
        cursor: "#E0DEF4",
        indexed: [
            "#393552", "#EB6F92", "#9CCFD8", "#F6C177", "#3E8FB0", "#C4A7E7", "#EA9A97", "#E0DEF4",
            "#6E6A86", "#EB6F92", "#9CCFD8", "#F6C177", "#3E8FB0", "#C4A7E7", "#EA9A97", "#E0DEF4",
        ],
    },
    TerminalPalette {
        id: "Royal",
        name: "Royal",
        primary: false,
        foreground: "#514968",
        background: "#100815",
        cursor: "#514968",
        indexed: [
            "#241F2B", "#91284C", "#23801C", "#B49D27", "#6580B0", "#674D96", "#8AAABE", "#524966",
            "#312D3D", "#D5356C", "#2CD946", "#FDE83B", "#90BAF9", "#A479E3", "#ACD4EB", "#9E8CBD",
        ],
    },
    TerminalPalette {
        id: "rxvt",
        name: "RXVT",
        primary: false,
        foreground: "#ffffff",
        background: "#000000",
        cursor: "#ffffff",
        indexed: [
            "#000000", "#cd0000", "#00cd00", "#cdcd00", "#0000cd", "#cd00cd", "#00cdcd", "#faebd7",
            "#404040", "#ff0000", "#00ff00", "#ffff00", "#0000ff", "#ff00ff", "#00ffff", "#ffffff",
        ],
    },
    TerminalPalette {
        id: "Sat",
        name: "Sat",
        primary: false,
        foreground: "#23476A",
        background: "#758480",
        cursor: "#23476A",
        indexed: [
            "#000000", "#DD0007", "#07DD00", "#DDD600", "#0007DD", "#D600DD", "#00DDD6", "#F2F2F2",
            "#7D7D7D", "#FF7478", "#78FF74", "#FFFA74", "#7478FF", "#FA74FF", "#74FFFA", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Sea Shells",
        name: "Sea Shells",
        primary: false,
        foreground: "#DEB88D",
        background: "#09141B",
        cursor: "#DEB88D",
        indexed: [
            "#17384C", "#D15123", "#027C9B", "#FCA02F", "#1E4950", "#68D4F1", "#50A3B5", "#DEB88D",
            "#434B53", "#D48678", "#628D98", "#FDD39F", "#1BBCDD", "#BBE3EE", "#87ACB4", "#FEE4CE",
        ],
    },
    TerminalPalette {
        id: "Seafoam Pastel",
        name: "Seafoam Pastel",
        primary: false,
        foreground: "#D4E7D4",
        background: "#243435",
        cursor: "#D4E7D4",
        indexed: [
            "#757575", "#825D4D", "#728C62", "#ADA16D", "#4D7B82", "#8A7267", "#729494", "#E0E0E0",
            "#8A8A8A", "#CF937A", "#98D9AA", "#FAE79D", "#7AC3CF", "#D6B2A1", "#ADE0E0", "#E0E0E0",
        ],
    },
    TerminalPalette {
        id: "Selenized",
        name: "Selenized",
        primary: false,
        foreground: "#adbcbc",
        background: "#103c48",
        cursor: "#adbcbc",
        indexed: [
            "#103c48", "#fa5750", "#75b938", "#dbb32d", "#4695f7", "#f275be", "#41c7b9", "#adbcbc",
            "#184956", "#ff665c", "#84c747", "#ebc13d", "#58a3ff", "#ff84cd", "#53d6c7", "#cad8d9",
        ],
    },
    TerminalPalette {
        id: "Seti",
        name: "Seti",
        primary: false,
        foreground: "#CACECD",
        background: "#111213",
        cursor: "#CACECD",
        indexed: [
            "#323232", "#C22832", "#8EC43D", "#E0C64F", "#43A5D5", "#8B57B5", "#8EC43D", "#EEEEEE",
            "#323232", "#C22832", "#8EC43D", "#E0C64F", "#43A5D5", "#8B57B5", "#8EC43D", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Shaman",
        name: "Shaman",
        primary: false,
        foreground: "#405555",
        background: "#001015",
        cursor: "#405555",
        indexed: [
            "#012026", "#B2302D", "#00A941", "#5E8BAA", "#449A86", "#00599D", "#5D7E19", "#405555",
            "#384451", "#FF4242", "#2AEA5E", "#8ED4FD", "#61D5BA", "#1298FF", "#98D028", "#58FBD6",
        ],
    },
    TerminalPalette {
        id: "Shel",
        name: "Shel",
        primary: false,
        foreground: "#4882CD",
        background: "#2A201F",
        cursor: "#4882CD",
        indexed: [
            "#2C2423", "#AB2463", "#6CA323", "#AB6423", "#2C64A2", "#6C24A2", "#2CA363", "#918988",
            "#918988", "#F588B9", "#C2EE86", "#F5BA86", "#8FBAEC", "#C288EC", "#8FEEB9", "#F5EEEC",
        ],
    },
    TerminalPalette {
        id: "Slate",
        name: "Slate",
        primary: false,
        foreground: "#35B1D2",
        background: "#222222",
        cursor: "#35B1D2",
        indexed: [
            "#222222", "#E2A8BF", "#81D778", "#C4C9C0", "#264B49", "#A481D3", "#15AB9C", "#02C5E0",
            "#FFFFFF", "#FFCDD9", "#BEFFA8", "#D0CCCA", "#7AB0D2", "#C5A7D9", "#8CDFE0", "#E0E0E0",
        ],
    },
    TerminalPalette {
        id: "Smyck",
        name: "Smyck",
        primary: false,
        foreground: "#F7F7F7",
        background: "#242424",
        cursor: "#F7F7F7",
        indexed: [
            "#000000", "#C75646", "#8EB33B", "#D0B03C", "#72B3CC", "#C8A0D1", "#218693", "#B0B0B0",
            "#5D5D5D", "#E09690", "#CDEE69", "#FFE377", "#9CD9F0", "#FBB1F9", "#77DFD8", "#F7F7F7",
        ],
    },
    TerminalPalette {
        id: "Snazzy",
        name: "Snazzy",
        primary: false,
        foreground: "#EFF0EB",
        background: "#282A36",
        cursor: "#97979B",
        indexed: [
            "#282A36", "#FF5C57", "#5AF78E", "#F3F99D", "#57C7FF", "#FF6AC1", "#9AEDFE", "#F1F1F0",
            "#686868", "#FF5C57", "#5AF78E", "#F3F99D", "#57C7FF", "#FF6AC1", "#9AEDFE", "#EFF0EB",
        ],
    },
    TerminalPalette {
        id: "Soft Server",
        name: "Soft Server",
        primary: false,
        foreground: "#99A3A2",
        background: "#242626",
        cursor: "#99A3A2",
        indexed: [
            "#000000", "#A2686A", "#9AA56A", "#A3906A", "#6B8FA3", "#6A71A3", "#6BA58F", "#99A3A2",
            "#666C6C", "#DD5C60", "#BFDF55", "#DEB360", "#62B1DF", "#606EDF", "#64E39C", "#D2E0DE",
        ],
    },
    TerminalPalette {
        id: "Solarized",
        name: "Solarized",
        primary: false,
        foreground: "#839496",
        background: "#002B36",
        cursor: "#839496",
        indexed: [
            "#073642", "#DC322F", "#859900", "#CF9A6B", "#268BD2", "#D33682", "#2AA198", "#EEE8D5",
            "#657B83", "#D87979", "#88CF76", "#657B83", "#2699FF", "#D33682", "#43B8C3", "#FDF6E3",
        ],
    },
    TerminalPalette {
        id: "solarized",
        name: "Solarized",
        primary: true,
        foreground: "#839496",
        background: "#002b36",
        cursor: "#839496",
        indexed: [
            "#073642", "#dc322f", "#859900", "#b58900", "#268bd2", "#d33682", "#2aa198", "#eee8d5",
            "#002b36", "#cb4b16", "#586e75", "#657b83", "#839496", "#6c71c4", "#93a1a1", "#fdf6e3",
        ],
    },
    TerminalPalette {
        id: "Solarized Light",
        name: "Solarized Light",
        primary: true,
        foreground: "#657B83",
        background: "#FDF6E3",
        cursor: "#657B83",
        indexed: [
            "#073642", "#DC322F", "#859900", "#B58900", "#268BD2", "#D33682", "#2AA198", "#EEE8D5",
            "#002B36", "#CB4B16", "#586E75", "#657B83", "#839496", "#6C71C4", "#93A1A1", "#FDF6E3",
        ],
    },
    TerminalPalette {
        id: "Solarized Darcula",
        name: "Solarized Darcula",
        primary: false,
        foreground: "#D2D8D9",
        background: "#3D3F41",
        cursor: "#D2D8D9",
        indexed: [
            "#25292A", "#F24840", "#629655", "#B68800", "#2075C7", "#797FD4", "#15968D", "#D2D8D9",
            "#25292A", "#F24840", "#629655", "#B68800", "#2075C7", "#797FD4", "#15968D", "#D2D8D9",
        ],
    },
    TerminalPalette {
        id: "Solarized Dark Higher Contrast",
        name: "Solarized Dark Higher Contrast",
        primary: false,
        foreground: "#9CC2C3",
        background: "#001E27",
        cursor: "#9CC2C3",
        indexed: [
            "#002831", "#D11C24", "#6CBE6C", "#A57706", "#2176C7", "#C61C6F", "#259286", "#EAE3CB",
            "#006488", "#F5163B", "#51EF84", "#B27E28", "#178EC8", "#E24D8E", "#00B39E", "#FCF4DC",
        ],
    },
    TerminalPalette {
        id: "Sonokai",
        name: "Sonokai",
        primary: false,
        foreground: "#E2E2E3",
        background: "#2C2E34",
        cursor: "#E2E2E3",
        indexed: [
            "#2C2E34", "#FC5D7C", "#9ED072", "#E7C664", "#F39660", "#B39DF3", "#76CCE0", "#E2E2E3",
            "#7F8490", "#FC5D7C", "#9ED072", "#E7C664", "#F39660", "#B39DF3", "#76CCE0", "#E2E2E3",
        ],
    },
    TerminalPalette {
        id: "Spacedust",
        name: "Spacedust",
        primary: false,
        foreground: "#ECF0C1",
        background: "#0A1E24",
        cursor: "#ECF0C1",
        indexed: [
            "#6E5346", "#E35B00", "#5CAB96", "#E3CD7B", "#0F548B", "#E35B00", "#06AFC7", "#F0F1CE",
            "#684C31", "#FF8A3A", "#AECAB8", "#FFC878", "#67A0CE", "#FF8A3A", "#83A7B4", "#FEFFF1",
        ],
    },
    TerminalPalette {
        id: "Spacegray",
        name: "Spacegray",
        primary: false,
        foreground: "#B3B8C3",
        background: "#20242D",
        cursor: "#B3B8C3",
        indexed: [
            "#000000", "#B04B57", "#87B379", "#E5C179", "#7D8FA4", "#A47996", "#85A7A5", "#B3B8C3",
            "#000000", "#B04B57", "#87B379", "#E5C179", "#7D8FA4", "#A47996", "#85A7A5", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Spacegray Eighties",
        name: "Spacegray Eighties",
        primary: false,
        foreground: "#BDBAAE",
        background: "#222222",
        cursor: "#BDBAAE",
        indexed: [
            "#15171C", "#EC5F67", "#81A764", "#FEC254", "#5486C0", "#BF83C1", "#57C2C1", "#EFECE7",
            "#555555", "#FF6973", "#93D493", "#FFD256", "#4D84D1", "#FF55FF", "#83E9E4", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Spacegray Eighties Dull",
        name: "Spacegray Eighties Dull",
        primary: false,
        foreground: "#C9C6BC",
        background: "#222222",
        cursor: "#C9C6BC",
        indexed: [
            "#15171C", "#B24A56", "#92B477", "#C6735A", "#7C8FA5", "#A5789E", "#80CDCB", "#B3B8C3",
            "#555555", "#EC5F67", "#89E986", "#FEC254", "#5486C0", "#BF83C1", "#58C2C1", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Spring",
        name: "Spring",
        primary: false,
        foreground: "#ECF0C1",
        background: "#0A1E24",
        cursor: "#ECF0C1",
        indexed: [
            "#000000", "#FF4D83", "#1F8C3B", "#1FC95B", "#1DD3EE", "#8959A8", "#3E999F", "#FFFFFF",
            "#000000", "#FF0021", "#1FC231", "#D5B807", "#15A9FD", "#8959A8", "#3E999F", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Square",
        name: "Square",
        primary: false,
        foreground: "#A1A1A1",
        background: "#0A1E24",
        cursor: "#A1A1A1",
        indexed: [
            "#050505", "#E9897C", "#B6377D", "#ECEBBE", "#A9CDEB", "#75507B", "#C9CAEC", "#F2F2F2",
            "#141414", "#F99286", "#C3F786", "#FCFBCC", "#B6DEFB", "#AD7FA8", "#D7D9FC", "#E2E2E2",
        ],
    },
    TerminalPalette {
        id: "Srcery",
        name: "Srcery",
        primary: false,
        foreground: "#FCE8C3",
        background: "#1C1B19",
        cursor: "#FBB829",
        indexed: [
            "#1C1B19", "#EF2F27", "#519F50", "#FBB829", "#2C78BF", "#E02C6D", "#0AAEB3", "#BAA67F",
            "#918175", "#F75341", "#98BC37", "#FED06E", "#68A8E4", "#FF5C8F", "#2BE4D0", "#FCE8C3",
        ],
    },
    TerminalPalette {
        id: "Summer Pop",
        name: "Summer Pop",
        primary: false,
        foreground: "#FFFFFF",
        background: "#272822",
        cursor: "#FFFFFF",
        indexed: [
            "#666666", "#FF1E8E", "#8EFF1E", "#FFFB00", "#1E8EFF", "#E500E5", "#00E5E5", "#E5E5E5",
            "#666666", "#FF1E8E", "#8EFF1E", "#FFFB00", "#1E8EFF", "#E500E5", "#00E5E5", "#E5E5E5",
        ],
    },
    TerminalPalette {
        id: "Sundried",
        name: "Sundried",
        primary: false,
        foreground: "#C9C9C9",
        background: "#1A1818",
        cursor: "#C9C9C9",
        indexed: [
            "#302B2A", "#A7463D", "#587744", "#9D602A", "#485B98", "#864651", "#9C814F", "#C9C9C9",
            "#4D4E48", "#AA000C", "#128C21", "#FC6A21", "#7999F7", "#FD8AA1", "#FAD484", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Sweet Eliverlara",
        name: "Sweet Eliverlara",
        primary: false,
        foreground: "#C3C7D1",
        background: "#282C34",
        cursor: "#C3C7D1",
        indexed: [
            "#282C34", "#ED254E", "#71F79F", "#F9DC5C", "#7CB7FF", "#C74DED", "#00C1E4", "#DCDFE4",
            "#282C34", "#ED254E", "#71F79F", "#F9DC5C", "#7CB7FF", "#C74DED", "#00C1E4", "#DCDFE4",
        ],
    },
    TerminalPalette {
        id: "Sweet Terminal",
        name: "Sweet Terminal",
        primary: false,
        foreground: "#FFFFFF",
        background: "#222235",
        cursor: "#FFFFFF",
        indexed: [
            "#3F3F54", "#F60055", "#06C993", "#9700BE", "#F69154", "#EC89CB", "#60ADEC", "#ABB2BF",
            "#959DCB", "#F60055", "#06C993", "#9700BE", "#F69154", "#EC89CB", "#00DDED", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Symphonic",
        name: "Symphonic",
        primary: false,
        foreground: "#FFFFFF",
        background: "#000000",
        cursor: "#FFFFFF",
        indexed: [
            "#000000", "#DC322F", "#56DB3A", "#FF8400", "#0084D4", "#B729D9", "#CCCCFF", "#FFFFFF",
            "#1B1D21", "#DC322F", "#56DB3A", "#FF8400", "#0084D4", "#B729D9", "#CCCCFF", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Synthwave",
        name: "Synthwave",
        primary: false,
        foreground: "#FFFFFF",
        background: "#262335",
        cursor: "#03EDF9",
        indexed: [
            "#011627", "#FE4450", "#72F1B8", "#FEDE5D", "#03EDF9", "#FF7EDB", "#03EDF9", "#FFFFFF",
            "#575656", "#FE4450", "#72F1B8", "#FEDE5D", "#03EDF9", "#FF7EDB", "#03EDF9", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Synthwave Alpha",
        name: "Synthwave Alpha",
        primary: false,
        foreground: "#F2F2E3",
        background: "#241B30",
        cursor: "#F2F2E3",
        indexed: [
            "#241B30", "#9A0048", "#00986C", "#ADAD3E", "#6E29AD", "#B300AD", "#00B0B1", "#B9B1BC",
            "#7F7094", "#E60A70", "#0AE4A4", "#F9F972", "#AA54F9", "#FF00F6", "#00FBFD", "#F2F2E3",
        ],
    },
    TerminalPalette {
        id: "tango",
        name: "Tango",
        primary: false,
        foreground: "#d3d7cf",
        background: "#2e3436",
        cursor: "#d3d7cf",
        indexed: [
            "#2e3436", "#cc0000", "#4e9a06", "#c4a000", "#3465a4", "#75507b", "#06989a", "#d3d7cf",
            "#555753", "#ef2929", "#8ae234", "#fce94f", "#729fcf", "#ad7fa8", "#34e2e2", "#eeeeec",
        ],
    },
    TerminalPalette {
        id: "Teerb",
        name: "Teerb",
        primary: false,
        foreground: "#D0D0D0",
        background: "#262626",
        cursor: "#D0D0D0",
        indexed: [
            "#1C1C1C", "#D68686", "#AED686", "#D7AF87", "#86AED6", "#D6AED6", "#8ADBB4", "#D0D0D0",
            "#1C1C1C", "#D68686", "#AED686", "#E4C9AF", "#86AED6", "#D6AED6", "#B1E7DD", "#EFEFEF",
        ],
    },
    TerminalPalette {
        id: "Tender",
        name: "Tender",
        primary: false,
        foreground: "#EEEEEE",
        background: "#282828",
        cursor: "#EEEEEE",
        indexed: [
            "#1D1D1D", "#C5152F", "#C9D05C", "#FFC24B", "#B3DEEF", "#D3B987", "#73CEF4", "#EEEEEE",
            "#323232", "#F43753", "#D9E066", "#FACC72", "#C0EAFB", "#EFD093", "#A1D6EC", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Terminal Basic",
        name: "Terminal Basic",
        primary: false,
        foreground: "#000000",
        background: "#ffffff",
        cursor: "#7f7f7f",
        indexed: [
            "#000000", "#990000", "#00a600", "#999900", "#0000b2", "#b200b2", "#00a6b2", "#bfbfbf",
            "#666666", "#e50000", "#00d900", "#e5e500", "#0000ff", "#e500e5", "#00e5e5", "#e5e5e5",
        ],
    },
    TerminalPalette {
        id: "Terminix Dark",
        name: "Terminix Dark",
        primary: false,
        foreground: "#868A8C",
        background: "#091116",
        cursor: "#868A8C",
        indexed: [
            "#282A2E", "#A54242", "#A1B56C", "#DE935F", "#225555", "#85678F", "#5E8D87", "#777777",
            "#373B41", "#C63535", "#608360", "#FA805A", "#449DA1", "#BA8BAF", "#86C1B9", "#C5C8C6",
        ],
    },
    TerminalPalette {
        id: "Thayer Bright",
        name: "Thayer Bright",
        primary: false,
        foreground: "#F8F8F8",
        background: "#1B1D1E",
        cursor: "#F8F8F8",
        indexed: [
            "#1B1D1E", "#F92672", "#4DF840", "#F4FD22", "#2757D6", "#8C54FE", "#38C8B5", "#CCCCC6",
            "#505354", "#FF5995", "#B6E354", "#FEED6C", "#3F78FF", "#9E6FFE", "#23CFD5", "#F8F8F2",
        ],
    },
    TerminalPalette {
        id: "Tin",
        name: "Tin",
        primary: false,
        foreground: "#FFFFFF",
        background: "#2E2E35",
        cursor: "#FFFFFF",
        indexed: [
            "#000000", "#8D534E", "#4E8D53", "#888D4E", "#534E8D", "#8D4E88", "#4E888D", "#FFFFFF",
            "#000000", "#B57D78", "#78B57D", "#B0B578", "#7D78B5", "#B578B0", "#78B0B5", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Tokyo Night",
        name: "Tokyo Night",
        primary: true,
        foreground: "#C0CAF5",
        background: "#1A1B26",
        cursor: "#C0CAF5",
        indexed: [
            "#414868", "#F7768E", "#9ECE6A", "#E0AF68", "#7AA2F7", "#BB9AF7", "#7DCFFF", "#A9B1D6",
            "#414868", "#F7768E", "#9ECE6A", "#E0AF68", "#7AA2F7", "#BB9AF7", "#7DCFFF", "#C0CAF5",
        ],
    },
    TerminalPalette {
        id: "Tokyo Night Day",
        name: "Tokyo Night Day",
        primary: false,
        foreground: "#3760bf",
        background: "#e1e2e7",
        cursor: "#3760bf",
        indexed: [
            "#e9e9ed", "#f52a65", "#587539", "#8c6c3e", "#2e7de9", "#9854f1", "#007197", "#6172b0",
            "#a1a6c5", "#f52a65", "#587539", "#8c6c3e", "#2e7de9", "#9854f1", "#007197", "#3760bf",
        ],
    },
    TerminalPalette {
        id: "Tokyo Night Light",
        name: "Tokyo Night Light",
        primary: false,
        foreground: "#565A6E",
        background: "#D5D6DB",
        cursor: "#565A6E",
        indexed: [
            "#0F0F14", "#8C4351", "#485E30", "#8F5E15", "#34548A", "#5A4A78", "#0F4B6E", "#343B58",
            "#9699A3", "#8C4351", "#485E30", "#8F5E15", "#34548A", "#5A4A78", "#0F4B6E", "#343B58",
        ],
    },
    TerminalPalette {
        id: "Tokyo Night Moon",
        name: "Tokyo Night Moon",
        primary: false,
        foreground: "#c8d3f5",
        background: "#222436",
        cursor: "#c8d3f5",
        indexed: [
            "#1b1d2b", "#ff757f", "#c3e88d", "#ffc777", "#82aaff", "#c099ff", "#86e1fc", "#828bb8",
            "#444a73", "#ff757f", "#c3e88d", "#ffc777", "#82aaff", "#c099ff", "#86e1fc", "#c8d3f5",
        ],
    },
    TerminalPalette {
        id: "Tokyo Night Storm",
        name: "Tokyo Night Storm",
        primary: false,
        foreground: "#C0CAF5",
        background: "#24283B",
        cursor: "#C0CAF5",
        indexed: [
            "#414868", "#F7768E", "#9ECE6A", "#E0AF68", "#7AA2F7", "#BB9AF7", "#7DCFFF", "#C0CAF5",
            "#414868", "#F7768E", "#9ECE6A", "#E0AF68", "#7AA2F7", "#BB9AF7", "#7DCFFF", "#C0CAF5",
        ],
    },
    TerminalPalette {
        id: "Tomorrow",
        name: "Tomorrow",
        primary: false,
        foreground: "#4D4D4C",
        background: "#FFFFFF",
        cursor: "#4C4C4C",
        indexed: [
            "#000000", "#C82828", "#718C00", "#EAB700", "#4171AE", "#8959A8", "#3E999F", "#FFFEFE",
            "#000000", "#C82828", "#708B00", "#E9B600", "#4170AE", "#8958A7", "#3D999F", "#FFFEFE",
        ],
    },
    TerminalPalette {
        id: "Tomorrow Night",
        name: "Tomorrow Night",
        primary: false,
        foreground: "#C5C8C6",
        background: "#1D1F21",
        cursor: "#C4C8C5",
        indexed: [
            "#000000", "#CC6666", "#B5BD68", "#F0C674", "#81A2BE", "#B293BB", "#8ABEB7", "#FFFEFE",
            "#000000", "#CC6666", "#B5BD68", "#F0C574", "#80A1BD", "#B294BA", "#8ABDB6", "#FFFEFE",
        ],
    },
    TerminalPalette {
        id: "Tomorrow Night Blue",
        name: "Tomorrow Night Blue",
        primary: false,
        foreground: "#FFFEFE",
        background: "#002451",
        cursor: "#FFFEFE",
        indexed: [
            "#000000", "#FF9DA3", "#D1F1A9", "#FFEEAD", "#BBDAFF", "#EBBBFF", "#99FFFF", "#FFFEFE",
            "#000000", "#FF9CA3", "#D0F0A8", "#FFEDAC", "#BADAFF", "#EBBAFF", "#99FFFF", "#FFFEFE",
        ],
    },
    TerminalPalette {
        id: "Tomorrow Night Bright",
        name: "Tomorrow Night Bright",
        primary: false,
        foreground: "#E9E9E9",
        background: "#000000",
        cursor: "#E9E9E9",
        indexed: [
            "#000000", "#D54E53", "#B9CA49", "#E7C547", "#79A6DA", "#C397D8", "#70C0B1", "#FFFEFE",
            "#000000", "#D44D53", "#B9C949", "#E6C446", "#79A6DA", "#C396D7", "#70C0B1", "#FFFEFE",
        ],
    },
    TerminalPalette {
        id: "Tomorrow Night Eighties",
        name: "Tomorrow Night Eighties",
        primary: false,
        foreground: "#CCCCCC",
        background: "#2C2C2C",
        cursor: "#CCCCCC",
        indexed: [
            "#000000", "#F27779", "#99CC99", "#FFCC66", "#6699CC", "#CC99CC", "#66CCCC", "#FFFEFE",
            "#000000", "#F17779", "#99CC99", "#FFCC66", "#6699CC", "#CC99CC", "#66CCCC", "#FFFEFE",
        ],
    },
    TerminalPalette {
        id: "Toy Chest",
        name: "Toy Chest",
        primary: false,
        foreground: "#31D07B",
        background: "#24364B",
        cursor: "#31D07B",
        indexed: [
            "#2C3F58", "#BE2D26", "#1A9172", "#DB8E27", "#325D96", "#8A5EDC", "#35A08F", "#23D183",
            "#336889", "#DD5944", "#31D07B", "#E7D84B", "#34A6DA", "#AE6BDC", "#42C3AE", "#D5D5D5",
        ],
    },
    TerminalPalette {
        id: "Treehouse",
        name: "Treehouse",
        primary: false,
        foreground: "#786B53",
        background: "#191919",
        cursor: "#786B53",
        indexed: [
            "#321300", "#B2270E", "#44A900", "#AA820C", "#58859A", "#97363D", "#B25A1E", "#786B53",
            "#433626", "#ED5D20", "#55F238", "#F2B732", "#85CFED", "#E14C5A", "#F07D14", "#FFC800",
        ],
    },
    TerminalPalette {
        id: "Twilight",
        name: "Twilight",
        primary: false,
        foreground: "#FFFFD4",
        background: "#141414",
        cursor: "#FFFFD4",
        indexed: [
            "#141414", "#C06D44", "#AFB97A", "#C2A86C", "#44474A", "#B4BE7C", "#778385", "#FFFFD4",
            "#262626", "#DE7C4C", "#CCD88C", "#E2C47E", "#5A5E62", "#D0DC8E", "#8A989B", "#FFFFD4",
        ],
    },
    TerminalPalette {
        id: "Ubuntu",
        name: "Ubuntu",
        primary: false,
        foreground: "#FFFFFF",
        background: "#300A24",
        cursor: "#FFFFFF",
        indexed: [
            "#2E3436", "#CC0000", "#4E9A06", "#C4A000", "#3465A4", "#75507B", "#06989A", "#D3D7CF",
            "#555753", "#EF2929", "#8AE234", "#FCE94F", "#729FCF", "#AD7FA8", "#34E2E2", "#EEEEEC",
        ],
    },
    TerminalPalette {
        id: "Ura",
        name: "Ura",
        primary: false,
        foreground: "#23476A",
        background: "#FEFFEE",
        cursor: "#23476A",
        indexed: [
            "#000000", "#C21B6F", "#6FC21B", "#C26F1B", "#1B6FC2", "#6F1BC2", "#1BC26F", "#808080",
            "#808080", "#EE84B9", "#B9EE84", "#EEB984", "#84B9EE", "#B984EE", "#84EEB9", "#E5E5E5",
        ],
    },
    TerminalPalette {
        id: "Urple",
        name: "Urple",
        primary: false,
        foreground: "#877A9B",
        background: "#1B1B23",
        cursor: "#877A9B",
        indexed: [
            "#000000", "#B0425B", "#37A415", "#AD5C42", "#564D9B", "#6C3CA1", "#808080", "#87799C",
            "#5D3225", "#FF6388", "#29E620", "#F08161", "#867AED", "#A05EEE", "#EAEAEA", "#BFA3FF",
        ],
    },
    TerminalPalette {
        id: "Vag",
        name: "Vag",
        primary: false,
        foreground: "#D9E6F2",
        background: "#191F1D",
        cursor: "#D9E6F2",
        indexed: [
            "#303030", "#A87139", "#39A871", "#71A839", "#7139A8", "#A83971", "#3971A8", "#8A8A8A",
            "#494949", "#B0763B", "#3BB076", "#76B03B", "#763BB0", "#B03B76", "#3B76B0", "#CFCFCF",
        ],
    },
    TerminalPalette {
        id: "Vaughn",
        name: "Vaughn",
        primary: false,
        foreground: "#DCDCCC",
        background: "#25234F",
        cursor: "#DCDCCC",
        indexed: [
            "#25234F", "#705050", "#60B48A", "#DFAF8F", "#5555FF", "#F08CC3", "#8CD0D3", "#709080",
            "#709080", "#DCA3A3", "#60B48A", "#F0DFAF", "#5555FF", "#EC93D3", "#93E0E3", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Vibrant Ink",
        name: "Vibrant Ink",
        primary: false,
        foreground: "#FFFFFF",
        background: "#000000",
        cursor: "#FFFFFF",
        indexed: [
            "#878787", "#FF6600", "#CCFF04", "#FFCC00", "#44B4CC", "#9933CC", "#44B4CC", "#F5F5F5",
            "#555555", "#FF0000", "#00FF00", "#FFFF00", "#0000FF", "#FF00FF", "#00FFFF", "#E5E5E5",
        ],
    },
    TerminalPalette {
        id: "Vs Code",
        name: "VS Code",
        primary: true,
        foreground: "#CCCCCC",
        background: "#1E1E1E",
        cursor: "#CCCCCC",
        indexed: [
            "#6A787A", "#E9653B", "#39E9A8", "#E5B684", "#44AAE6", "#E17599", "#3DD5E7", "#C3DDE1",
            "#598489", "#E65029", "#00FF9A", "#E89440", "#009AFB", "#FF578F", "#5FFFFF", "#D9FBFF",
        ],
    },
    TerminalPalette {
        id: "Warm Neon",
        name: "Warm Neon",
        primary: false,
        foreground: "#AFDAB6",
        background: "#404040",
        cursor: "#AFDAB6",
        indexed: [
            "#000000", "#E24346", "#39B13A", "#DAE145", "#4261C5", "#F920FB", "#2ABBD4", "#D0B8A3",
            "#FEFCFC", "#E97071", "#9CC090", "#DDDA7A", "#7B91D6", "#F674BA", "#5ED1E5", "#D8C8BB",
        ],
    },
    TerminalPalette {
        id: "Website",
        name: "Website",
        primary: false,
        foreground: "#d1b890",
        background: "#132f35",
        cursor: "#d1b890",
        indexed: [
            "#183c44", "#da4949", "#bcca15", "#ffb02e", "#35a6e6", "#d343a2", "#38c995", "#ffe8c1",
            "#235662", "#ff5757", "#ecff14", "#ffd694", "#4cbfff", "#ff4cc2", "#35ffb6", "#ffd48f",
        ],
    },
    TerminalPalette {
        id: "Wez",
        name: "Wez",
        primary: false,
        foreground: "#B3B3B3",
        background: "#000000",
        cursor: "#B3B3B3",
        indexed: [
            "#000000", "#CC5555", "#55CC55", "#CDCD55", "#5555CC", "#CC55CC", "#7ACACA", "#CCCCCC",
            "#555555", "#FF5555", "#55FF55", "#FFFF55", "#5555FF", "#FF55FF", "#55FFFF", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Wild Cherry",
        name: "Wild Cherry",
        primary: false,
        foreground: "#DAFAFF",
        background: "#1F1726",
        cursor: "#DAFAFF",
        indexed: [
            "#000507", "#D94085", "#2AB250", "#FFD16F", "#883CDC", "#ECECEC", "#C1B8B7", "#FFF8DE",
            "#009CC9", "#DA6BAC", "#F4DCA5", "#EAC066", "#308CBA", "#AE636B", "#FF919D", "#E4838D",
        ],
    },
    TerminalPalette {
        id: "Wombat",
        name: "Wombat",
        primary: false,
        foreground: "#DEDACF",
        background: "#171717",
        cursor: "#DEDACF",
        indexed: [
            "#000000", "#FF615A", "#B1E969", "#EBD99C", "#5DA9F6", "#E86AFF", "#82FFF7", "#DEDACF",
            "#313131", "#F58C80", "#DDF88F", "#EEE5B2", "#A5C7FF", "#DDAAFF", "#B7FFF9", "#FFFFFF",
        ],
    },
    TerminalPalette {
        id: "Wryan",
        name: "Wryan",
        primary: false,
        foreground: "#999993",
        background: "#101010",
        cursor: "#999993",
        indexed: [
            "#333333", "#8C4665", "#287373", "#7C7C99", "#395573", "#5E468C", "#31658C", "#899CA1",
            "#3D3D3D", "#BF4D80", "#53A6A6", "#9E9ECB", "#477AB3", "#7E62B3", "#6096BF", "#C0C0C0",
        ],
    },
    TerminalPalette {
        id: "Wzoreck",
        name: "Wzoreck",
        primary: false,
        foreground: "#FCFCFA",
        background: "#424043",
        cursor: "#FCFCFA",
        indexed: [
            "#2E3436", "#FC6386", "#424043", "#FCE94F", "#FB976B", "#75507B", "#34E2E2", "#FFFFFF",
            "#989595", "#FC6386", "#A9DC76", "#FCE94F", "#FB976B", "#AB9DF2", "#34E2E2", "#D1D1C0",
        ],
    },
    TerminalPalette {
        id: "xterm",
        name: "XTerm",
        primary: false,
        foreground: "#ffffff",
        background: "#000000",
        cursor: "#ffffff",
        indexed: [
            "#000000", "#cd0000", "#00cd00", "#cdcd00", "#0000ee", "#cd00cd", "#00cdcd", "#e5e5e5",
            "#7f7f7f", "#ff0000", "#00ff00", "#ffff00", "#5c5cff", "#ff00ff", "#00ffff", "#ffffff",
        ],
    },
    TerminalPalette {
        id: "Zenburn",
        name: "Zenburn",
        primary: false,
        foreground: "#DCDCCC",
        background: "#3F3F3F",
        cursor: "#DCDCCC",
        indexed: [
            "#4D4D4D", "#705050", "#60B48A", "#F0DFAF", "#506070", "#DC8CC3", "#8CD0D3", "#DCDCCC",
            "#709080", "#DCA3A3", "#C3BF9F", "#E0CF9F", "#94BFF3", "#EC93D3", "#93E0E3", "#FFFFFF",
        ],
    },
];

pub fn terminal_palette_by_id(id: &str) -> Option<&'static TerminalPalette> {
    PALETTES.iter().find(|palette| palette.id == id)
}

pub fn default_terminal_palette() -> &'static TerminalPalette {
    crate::config::read_value("terminal_palette")
        .and_then(|id| terminal_palette_by_id(&id))
        .unwrap_or_else(|| {
            terminal_palette_by_id(DEFAULT_TERMINAL_PALETTE_ID).expect("default terminal palette")
        })
}

pub fn set_default_terminal_palette(id: &str) {
    crate::config::write_value("terminal_palette", id);
}

pub fn primary_terminal_palettes() -> impl Iterator<Item = &'static TerminalPalette> {
    PRIMARY_TERMINAL_PALETTE_IDS
        .iter()
        .map(|id| terminal_palette_by_id(id).expect("primary terminal palette"))
}

pub fn is_primary_terminal_palette(id: &str) -> bool {
    PRIMARY_TERMINAL_PALETTE_IDS.contains(&id)
}

pub fn terminal_palette_display_order(show_all: bool) -> Vec<&'static TerminalPalette> {
    if show_all {
        let mut palettes = PALETTES.iter().collect::<Vec<_>>();
        palettes.sort_by_key(|palette| palette.name.to_lowercase());
        return palettes;
    }

    primary_terminal_palettes().collect()
}

pub fn terminal_palette_display_index(id: &str, show_all: bool) -> usize {
    if let Some(index) = terminal_palette_display_order(show_all)
        .iter()
        .position(|palette| palette.id == id)
    {
        return index;
    }

    PRIMARY_TERMINAL_PALETTE_IDS.len()
        + terminal_palette_display_order(true)
            .iter()
            .position(|palette| palette.id == id)
            .unwrap_or(usize::MAX - PRIMARY_TERMINAL_PALETTE_IDS.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serial_test::serial;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn palette_table_keeps_popular_primary_subset() {
        let names = primary_terminal_palettes()
            .map(|palette| palette.name)
            .collect::<Vec<_>>();

        assert_eq!(
            names,
            [
                "GNOME",
                "Dracula",
                "Catppuccin Mocha",
                "Catppuccin Latte",
                "Gruvbox",
                "Gruvbox Material",
                "Solarized",
                "Solarized Light",
                "Nord",
                "Tokyo Night",
                "Rosé Pine",
                "Github",
                "VS Code",
                "Monokai Dark",
                "High Contrast",
            ]
        );
    }

    #[test]
    fn palette_primary_flags_match_popular_subset() {
        for palette in PALETTES {
            assert_eq!(
                palette.primary,
                is_primary_terminal_palette(palette.id),
                "{} primary flag",
                palette.name
            );
        }
        assert_eq!(
            PALETTES.iter().filter(|palette| palette.primary).count(),
            PRIMARY_TERMINAL_PALETTE_IDS.len()
        );
    }

    #[test]
    fn palette_display_index_orders_all_cards_without_panicking() {
        let mut collapsed_indexes = std::collections::HashSet::new();
        let mut expanded_indexes = std::collections::HashSet::new();
        for palette in PALETTES {
            assert!(collapsed_indexes.insert(terminal_palette_display_index(palette.id, false)));
            assert!(expanded_indexes.insert(terminal_palette_display_index(palette.id, true)));
        }
        for (index, id) in PRIMARY_TERMINAL_PALETTE_IDS.iter().enumerate() {
            assert_eq!(terminal_palette_display_index(id, false), index);
        }
        let first_hidden_palette = PALETTES
            .iter()
            .find(|palette| !palette.primary)
            .expect("hidden palette");
        assert!(
            terminal_palette_display_index(first_hidden_palette.id, false)
                >= PRIMARY_TERMINAL_PALETTE_IDS.len()
        );
    }

    #[test]
    fn palette_table_contains_expanded_ptyxis_palettes() {
        assert!(PALETTES.len() > 200);
        assert_eq!(
            terminal_palette_by_id("3024").map(|palette| palette.name),
            Some("3024")
        );
        assert_eq!(
            terminal_palette_by_id("Aci").map(|palette| palette.name),
            Some("Aci")
        );
        assert_eq!(
            terminal_palette_by_id("Blazer").map(|palette| palette.name),
            Some("Blazer")
        );
    }

    #[test]
    #[serial]
    fn default_palette_uses_configured_palette_with_gnome_fallback() {
        let dir = std::env::temp_dir().join(format!(
            "chelotype-terminal-palette-config-{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("system time")
                .as_nanos()
        ));
        unsafe {
            std::env::set_var("CHELOTYPE_CONFIG_DIR", &dir);
        }

        assert_eq!(default_terminal_palette().id, DEFAULT_TERMINAL_PALETTE_ID);
        set_default_terminal_palette("dracula");
        assert_eq!(default_terminal_palette().name, "Dracula");
        crate::config::write_value("terminal_palette", "missing");
        assert_eq!(default_terminal_palette().id, DEFAULT_TERMINAL_PALETTE_ID);

        unsafe {
            std::env::remove_var("CHELOTYPE_CONFIG_DIR");
        }
        let _ = std::fs::remove_dir_all(dir);
    }
}
