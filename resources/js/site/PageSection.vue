<script setup lang="ts">
// Share links under a page, from the share_links module's `page_section` (modules/share_links/src/lib.rs).
// Plain links to each network's share page: nothing loads from them until the visitor clicks.
import { usePage } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import { Button } from '@/site/components/ui/button';
import { useI18n } from '@/shared/i18n';

type Network = 'x' | 'bluesky' | 'linkedin' | 'facebook' | 'email' | 'copy';

const props = defineProps<{ data: { title: string; networks: Network[] } }>();

const { t } = useI18n();
const page = usePage();
const copied = ref(false);

const url = computed(() => `${page.props.links.site.replace(/\/$/, '')}${page.url.split('?')[0]}`);

const NAMES: Record<Exclude<Network, 'copy'>, string> = {
    x: 'X',
    bluesky: 'Bluesky',
    linkedin: 'LinkedIn',
    facebook: 'Facebook',
    email: 'Email',
};

function href(network: Exclude<Network, 'copy'>): string {
    const link = encodeURIComponent(url.value);
    const title = encodeURIComponent(props.data.title);
    return {
        x: `https://x.com/intent/post?url=${link}&text=${title}`,
        bluesky: `https://bsky.app/intent/compose?text=${title}%20${link}`,
        linkedin: `https://www.linkedin.com/sharing/share-offsite/?url=${link}`,
        facebook: `https://www.facebook.com/sharer/sharer.php?u=${link}`,
        email: `mailto:?subject=${title}&body=${link}`,
    }[network];
}

const links = computed(() =>
    props.data.networks
        .filter((network): network is Exclude<Network, 'copy'> => network !== 'copy')
        .map((network) => ({ network, name: network === 'email' ? t('Email') : NAMES[network], href: href(network) })),
);

async function copy() {
    await navigator.clipboard.writeText(url.value);
    copied.value = true;
    setTimeout(() => (copied.value = false), 2000);
}
</script>

<template>
    <section class="mt-10 flex flex-wrap items-center gap-2" :aria-label="t('Share')">
        <span class="mr-1 text-sm text-muted-foreground">{{ t('Share') }}</span>
        <Button v-for="link in links" :key="link.network" as-child variant="outline" size="sm">
            <a
                :href="link.href"
                :target="link.network === 'email' ? undefined : '_blank'"
                rel="noopener noreferrer"
                :data-network="link.network"
                >{{ link.name }}</a
            >
        </Button>
        <Button v-if="data.networks.includes('copy')" variant="outline" size="sm" type="button" @click="copy">
            {{ copied ? t('Link copied') : t('Copy link') }}
        </Button>
    </section>
</template>
