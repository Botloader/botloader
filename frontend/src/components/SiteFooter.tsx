import { Box, Divider, Link, Typography } from "@mui/material";
import { LinkRouter } from "./LinkRouter";

export function SiteFooter() {
    return <Box component="footer" sx={{ mt: 4, mb: 2 }}>
        <Divider sx={{ mb: 2 }} />
        <Box display="flex" justifyContent="center" alignItems="center" gap={2} flexWrap="wrap">
            <Typography variant="body2" color="text.secondary">© Botloader</Typography>
            <LinkRouter to="/tos" variant="body2" color="text.secondary">Terms of Service</LinkRouter>
            <LinkRouter to="/privacy" variant="body2" color="text.secondary">Privacy Policy</LinkRouter>
            <Link href="mailto:contact@botloader.io" variant="body2" color="text.secondary">Contact</Link>
        </Box>
    </Box>
}
