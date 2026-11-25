=== FUN_14006ee50 14006ee50

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14006ee50(longlong *param_1,undefined8 *param_2,longlong param_3,undefined1 param_4)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  undefined8 uVar4;
  undefined8 uVar5;
  longlong *plVar6;
  longlong lVar7;
  ulonglong uVar8;
  undefined8 *puVar9;
  longlong lVar10;
  longlong lVar11;
  undefined1 auStack_88 [32];
  undefined1 local_68;
  undefined8 *local_58;
  longlong *local_50;
  ulonglong local_48;
  
  local_48 = DAT_1403f19c0 ^ (ulonglong)auStack_88;
  uVar8 = (longlong)param_2 - (longlong)param_1;
  while( true ) {
    if ((longlong)(uVar8 & 0xfffffffffffffff0) < 0x201) {
      FUN_14004da40(param_1,param_2);
      return;
    }
    if (param_3 < 1) break;
    FUN_14004e610(&local_58,param_1,param_2,param_4);
    plVar6 = local_50;
    puVar9 = local_58;
    param_3 = (param_3 >> 1) + (param_3 >> 2);
    if ((longlong)((longlong)local_58 - (longlong)param_1 & 0xfffffffffffffff0U) <
        (longlong)((longlong)param_2 - (longlong)local_50 & 0xfffffffffffffff0U)) {
      FUN_14006ee50(param_1,local_58,param_3,param_4);
      puVar9 = param_2;
      param_1 = plVar6;
    }
    else {
      FUN_14006ee50(local_50,param_2,param_3,param_4);
    }
    uVar8 = (longlong)puVar9 - (longlong)param_1;
    param_2 = puVar9;
  }
  lVar10 = (longlong)param_2 - (longlong)param_1 >> 4;
  lVar11 = (longlong)param_2 - (longlong)param_1 >> 5;
  if (0 < lVar11) {
    puVar9 = param_1 + lVar11 * 2 + -1;
    do {
      local_58 = (undefined8 *)puVar9[-1];
      lVar11 = lVar11 + -1;
      local_50 = (longlong *)*puVar9;
      puVar9[-1] = 0;
      *puVar9 = 0;
      local_68 = param_4;
      FUN_14004f460(param_1,lVar11,lVar10,&local_58);
      plVar6 = local_50;
      if (local_50 != (longlong *)0x0) {
        LOCK();
        plVar1 = local_50 + 1;
        lVar7 = *plVar1;
        *(int *)plVar1 = (int)*plVar1 + -1;
        UNLOCK();
        if ((int)lVar7 == 1) {
          (**(code **)*local_50)(local_50);
          LOCK();
          piVar2 = (int *)((longlong)plVar6 + 0xc);
          iVar3 = *piVar2;
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (iVar3 == 1) {
            (**(code **)(*plVar6 + 8))(plVar6);
          }
        }
      }
      puVar9 = puVar9 + -2;
    } while (0 < lVar11);
  }
  if (lVar10 < 2) {
    return;
  }
  do {
    puVar9 = param_2 + -2;
    local_58 = (undefined8 *)*puVar9;
    *puVar9 = 0;
    local_50 = (longlong *)param_2[-1];
    param_2[-1] = 0;
    uVar4 = param_1[1];
    param_1[1] = 0;
    uVar5 = *param_1;
    *param_1 = 0;
    plVar6 = (longlong *)param_2[-1];
    *puVar9 = uVar5;
    param_2[-1] = uVar4;
    if (plVar6 != (longlong *)0x0) {
      LOCK();
      plVar1 = plVar6 + 1;
      lVar11 = *plVar1;
      *(int *)plVar1 = (int)*plVar1 + -1;
      UNLOCK();
      if ((int)lVar11 == 1) {
        (**(code **)*plVar6)(plVar6);
        LOCK();
        piVar2 = (int *)((longlong)plVar6 + 0xc);
        iVar3 = *piVar2;
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar6 + 8))(plVar6);
        }
      }
    }
    local_68 = param_4;
    FUN_14004f460(param_1,0,(longlong)puVar9 - (longlong)param_1 >> 4,&local_58);
    plVar6 = local_50;
    if (local_50 != (longlong *)0x0) {
      LOCK();
      plVar1 = local_50 + 1;
      lVar11 = *plVar1;
      *(int *)plVar1 = (int)*plVar1 + -1;
      UNLOCK();
      if ((int)lVar11 == 1) {
        (**(code **)*local_50)(local_50);
        LOCK();
        piVar2 = (int *)((longlong)plVar6 + 0xc);
        iVar3 = *piVar2;
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar6 + 8))(plVar6);
        }
      }
    }
    param_2 = puVar9;
  } while (0x1f < (longlong)((longlong)puVar9 - (longlong)param_1 & 0xfffffffffffffff0U));
  return;
}


=== FUN_140075a60 140075a60

longlong * FUN_140075a60(longlong *param_1,longlong *param_2)

{
  int *piVar1;
  int iVar2;
  int iVar3;
  longlong lVar4;
  longlong lVar5;
  longlong lVar6;
  longlong lVar7;
  longlong *plVar8;
  int iVar9;
  longlong *plVar10;
  longlong *plVar11;
  longlong *plVar12;
  longlong *plVar13;
  bool bVar14;
  
  plVar10 = param_1;
  if (param_1 == param_2) {
    return param_2;
  }
  while (plVar10 = plVar10 + 2, plVar10 != param_2) {
    lVar4 = *plVar10;
    plVar13 = plVar10 + 1;
    lVar5 = *plVar13;
    *plVar13 = 0;
    *plVar10 = 0;
    iVar3 = *(int *)(lVar4 + 0x4c);
    iVar2 = *(int *)(*param_1 + 0x4c);
    bVar14 = SBORROW4(iVar3,iVar2);
    iVar9 = iVar3 - iVar2;
    if (iVar3 == iVar2) {
      iVar9 = *(int *)(*param_1 + 0x94);
      bVar14 = SBORROW4(iVar9,*(int *)(lVar4 + 0x94));
      iVar9 = iVar9 - *(int *)(lVar4 + 0x94);
    }
    plVar11 = plVar10;
    if (bVar14 == iVar9 < 0) {
      plVar13 = plVar10;
      while( true ) {
        lVar6 = plVar13[-2];
        iVar3 = *(int *)(lVar4 + 0x4c);
        iVar2 = *(int *)(lVar6 + 0x4c);
        bVar14 = SBORROW4(iVar3,iVar2);
        iVar9 = iVar3 - iVar2;
        if (iVar3 == iVar2) {
          bVar14 = SBORROW4(*(int *)(lVar6 + 0x94),*(int *)(lVar4 + 0x94));
          iVar9 = *(int *)(lVar6 + 0x94) - *(int *)(lVar4 + 0x94);
        }
        if (bVar14 == iVar9 < 0) break;
        lVar7 = plVar13[-1];
        plVar13[-1] = 0;
        plVar13[-2] = 0;
        plVar11 = (longlong *)plVar13[1];
        *plVar13 = lVar6;
        plVar13[1] = lVar7;
        if (plVar11 != (longlong *)0x0) {
          LOCK();
          plVar8 = plVar11 + 1;
          lVar6 = *plVar8;
          *(int *)plVar8 = (int)*plVar8 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*plVar11)(plVar11);
            LOCK();
            piVar1 = (int *)((longlong)plVar11 + 0xc);
            iVar2 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar2 == 1) {
              (**(code **)(*plVar11 + 8))(plVar11);
            }
          }
        }
        plVar13 = plVar13 + -2;
      }
      plVar11 = (longlong *)plVar13[1];
      plVar13[1] = lVar5;
      *plVar13 = lVar4;
    }
    else {
      while (plVar11 != param_1) {
        lVar6 = plVar13[-2];
        plVar12 = plVar13 + -2;
        lVar7 = plVar13[-3];
        plVar11 = plVar13 + -3;
        *plVar11 = 0;
        *plVar12 = 0;
        plVar8 = (longlong *)*plVar13;
        plVar13[-1] = lVar7;
        *plVar13 = lVar6;
        plVar13 = plVar12;
        if (plVar8 != (longlong *)0x0) {
          LOCK();
          plVar12 = plVar8 + 1;
          lVar6 = *plVar12;
          *(int *)plVar12 = (int)*plVar12 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*plVar8)(plVar8);
            LOCK();
            piVar1 = (int *)((longlong)plVar8 + 0xc);
            iVar2 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar2 == 1) {
              (**(code **)(*plVar8 + 8))(plVar8);
            }
          }
        }
      }
      plVar11 = (longlong *)param_1[1];
      param_1[1] = lVar5;
      *param_1 = lVar4;
    }
    if (plVar11 != (longlong *)0x0) {
      LOCK();
      plVar13 = plVar11 + 1;
      lVar4 = *plVar13;
      *(int *)plVar13 = (int)*plVar13 + -1;
      UNLOCK();
      if ((int)lVar4 == 1) {
        (**(code **)*plVar11)(plVar11);
        LOCK();
        piVar1 = (int *)((longlong)plVar11 + 0xc);
        iVar2 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar2 == 1) {
          (**(code **)(*plVar11 + 8))(plVar11);
        }
      }
    }
  }
  return param_2;
}


=== FUN_14006ec10 14006ec10

undefined8 * FUN_14006ec10(undefined8 *param_1,undefined8 param_2)

{
  int *piVar1;
  int iVar2;
  longlong *plVar3;
  longlong lVar4;
  undefined8 *puVar5;
  longlong *plVar6;
  undefined8 *puVar7;
  undefined8 *puVar8;
  longlong *plVar9;
  
  *param_1 = 0;
  param_1[1] = 0;
  puVar5 = (undefined8 *)FUN_1400f3188(0x98);
  if (puVar5 == (undefined8 *)0x0) {
    puVar5 = (undefined8 *)0x0;
  }
  else {
    *puVar5 = 0;
    puVar5[1] = 0;
    *(undefined4 *)(puVar5 + 1) = 1;
    *(undefined4 *)((longlong)puVar5 + 0xc) = 1;
    *puVar5 = std::
              _Ref_count_obj2<`public:_static_class_std::shared_ptr<ChuniNote>___cdecl_ChuniChartObject::create<ChuniNote>(ChuniNote_const&___ptr64)'::`2'::DummyClass>
              ::vftable;
    FUN_140069b60(puVar5 + 2,param_2);
    puVar5[2] = `public:_static_class_std::shared_ptr<ChuniNote>___cdecl_ChuniChartObject::create<ChuniNote>(ChuniNote_const&___ptr64)'
                ::__l2::DummyClass::vftable;
  }
  puVar8 = puVar5 + 2;
  *param_1 = puVar8;
  param_1[1] = puVar5;
  if (puVar8 == (undefined8 *)0x0) {
    plVar9 = (longlong *)0x0;
    puVar5 = (undefined8 *)0x0;
  }
  else {
    puVar7 = puVar8;
    if (puVar5 != (undefined8 *)0x0) {
      LOCK();
      *(int *)(puVar5 + 1) = *(int *)(puVar5 + 1) + 1;
      UNLOCK();
      puVar7 = (undefined8 *)*param_1;
    }
    plVar9 = (longlong *)param_1[1];
    puVar5 = puVar8;
    puVar8 = puVar7;
  }
  plVar6 = (longlong *)0x0;
  puVar7 = (undefined8 *)0x0;
  if (plVar9 != (longlong *)0x0) {
    LOCK();
    *(int *)((longlong)plVar9 + 0xc) = *(int *)((longlong)plVar9 + 0xc) + 1;
    UNLOCK();
    plVar6 = plVar9;
    puVar7 = puVar5;
  }
  puVar8[2] = puVar7;
  plVar3 = (longlong *)puVar8[3];
  puVar8[3] = plVar6;
  if (plVar3 != (longlong *)0x0) {
    LOCK();
    piVar1 = (int *)((longlong)plVar3 + 0xc);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 == 1) {
      (**(code **)(*plVar3 + 8))();
    }
  }
  if (plVar9 != (longlong *)0x0) {
    LOCK();
    plVar6 = plVar9 + 1;
    lVar4 = *plVar6;
    *(int *)plVar6 = (int)*plVar6 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plVar9)(plVar9);
      LOCK();
      piVar1 = (int *)((longlong)plVar9 + 0xc);
      iVar2 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar2 == 1) {
        (**(code **)(*plVar9 + 8))(plVar9);
      }
    }
  }
  return param_1;
}


=== FUN_1400d1150 1400d1150

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400d1150(longlong param_1,longlong *param_2)

{
  int *piVar1;
  short *psVar2;
  char cVar3;
  int iVar4;
  ulonglong uVar5;
  longlong *plVar6;
  short *psVar7;
  short *psVar8;
  ushort *puVar9;
  undefined8 uVar10;
  undefined8 *puVar11;
  longlong *plVar12;
  undefined8 ****ppppuVar13;
  short *psVar14;
  ulonglong uVar15;
  longlong lVar16;
  undefined4 uVar17;
  undefined4 extraout_XMM0_Da;
  undefined1 auStack_228 [32];
  undefined1 local_208;
  undefined8 local_1f8;
  undefined8 uStack_1f0;
  undefined8 local_1e8;
  undefined8 local_1e0;
  longlong local_1d8;
  undefined1 local_1d0 [32];
  undefined1 local_1b0 [32];
  undefined8 ****local_190;
  undefined8 uStack_188;
  ulonglong local_180;
  ulonglong local_178;
  longlong local_170;
  longlong *plStack_168;
  longlong local_160;
  longlong lStack_158;
  undefined8 local_150;
  undefined8 ****local_148;
  undefined8 uStack_140;
  longlong local_138;
  ulonglong local_130;
  undefined8 ****local_128 [2];
  longlong local_118;
  ulonglong local_110;
  undefined8 local_108;
  undefined8 uStack_100;
  undefined8 local_f8;
  undefined8 uStack_f0;
  undefined8 local_e8;
  undefined8 uStack_e0;
  undefined8 local_d8;
  undefined8 uStack_d0;
  undefined8 local_c8;
  undefined8 uStack_c0;
  undefined8 local_b8;
  undefined8 uStack_b0;
  undefined8 local_a8;
  undefined8 uStack_a0;
  undefined8 local_98;
  undefined8 uStack_90;
  undefined8 local_88;
  undefined8 uStack_80;
  undefined8 local_78;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_228;
  uStack_188 = 0;
  local_180 = 0;
  local_178 = 0xf;
  local_190 = (undefined8 ****)0x0;
  uVar5 = (**(code **)(*param_2 + 0x68))(param_2);
  if (local_180 < uVar5) {
    uVar15 = uVar5 - local_180;
    if (local_178 - local_180 < uVar15) {
      local_208 = 0;
      FUN_140003200(&local_190,uVar15);
    }
    else {
      ppppuVar13 = &local_190;
      if (0xf < local_178) {
        ppppuVar13 = local_190;
      }
      lVar16 = (longlong)ppppuVar13 + local_180;
      local_180 = uVar5;
      FUN_1402d2e00(lVar16,0,uVar15);
      *(undefined1 *)(lVar16 + uVar15) = 0;
    }
  }
  else {
    ppppuVar13 = &local_190;
    if (0xf < local_178) {
      ppppuVar13 = local_190;
    }
    local_180 = uVar5;
    *(undefined1 *)((longlong)ppppuVar13 + uVar5) = 0;
  }
  ppppuVar13 = &local_190;
  if (0xf < local_178) {
    ppppuVar13 = local_190;
  }
  (**(code **)(*param_2 + 0x70))(param_2,ppppuVar13,uVar5 & 0xffffffff);
  plVar6 = (longlong *)(**(code **)(*param_2 + 0x20))(param_2,&local_1d8);
  lVar16 = -1;
  do {
    lVar16 = lVar16 + 1;
  } while (*(short *)(*plVar6 + lVar16 * 2) != 0);
  local_148 = (undefined8 ****)0x0;
  uStack_140 = 0;
  local_138 = 0;
  local_130 = 0;
  FUN_140003b50(&local_148);
  LOCK();
  piVar1 = (int *)(local_1d8 + -8);
  iVar4 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  if (iVar4 < 2) {
    (**(code **)(**(longlong **)(local_1d8 + -0x18) + 8))();
  }
  ppppuVar13 = &local_148;
  if (7 < local_130) {
    ppppuVar13 = local_148;
  }
  psVar14 = (short *)((longlong)ppppuVar13 + local_138 * 2);
  psVar8 = psVar14;
  psVar7 = (short *)FUN_14000cac0();
  if (psVar7 != psVar8) {
    do {
      psVar2 = psVar14;
      if ((*psVar7 != 0x5c) && (*psVar7 != 0x2f)) break;
      psVar7 = psVar7 + 1;
    } while (psVar7 != psVar8);
    do {
      psVar14 = psVar2;
      if (psVar7 == psVar8) break;
      psVar8 = psVar14 + -1;
      if ((*psVar8 == 0x5c) || (psVar2 = psVar8, *psVar8 == 0x2f)) break;
    } while( true );
  }
  psVar8 = (short *)thunk_FUN_1400f0db0(psVar14);
  if ((psVar14 == psVar8) || (psVar7 = psVar8 + -1, psVar14 == psVar7)) {
LAB_1400d134f:
    psVar7 = psVar8;
  }
  else {
    if (*psVar7 != 0x2e) {
      for (psVar7 = psVar8 + -2; psVar14 != psVar7; psVar7 = psVar7 + -1) {
        if (*psVar7 == 0x2e) goto LAB_1400d1352;
      }
      goto LAB_1400d134f;
    }
    if ((psVar14 == psVar8 + -2) && (psVar8[-2] == 0x2e)) goto LAB_1400d134f;
  }
LAB_1400d1352:
  local_1f8 = 0;
  uStack_1f0 = 0;
  local_1e8 = 0;
  local_1e0 = 0;
  FUN_140003b50(&local_1f8,psVar7,(longlong)psVar8 - (longlong)psVar7 >> 1);
  FUN_1400034a0(local_1d0,&local_1f8);
  FUN_140034270(local_128,local_1d0);
  FUN_140002a40(local_1d0);
  FUN_140002a40(&local_1f8);
  ppppuVar13 = local_128;
  if (7 < local_110) {
    ppppuVar13 = local_128[0];
  }
  if (local_118 == 4) {
    puVar9 = &DAT_14034adc0;
    lVar16 = 4;
    do {
      if (*(ushort *)((longlong)(ppppuVar13 + -0x280695b8) + (longlong)puVar9) != *puVar9) {
        iVar4 = 1;
        if (*(ushort *)((longlong)(ppppuVar13 + -0x280695b8) + (longlong)puVar9) < *puVar9) {
          iVar4 = -1;
        }
        goto LAB_1400d13fc;
      }
      puVar9 = puVar9 + 1;
      lVar16 = lVar16 + -1;
    } while (lVar16 != 0);
    iVar4 = 0;
LAB_1400d13fc:
    if (iVar4 == 0) {
      local_108 = 0;
      uStack_100 = 0;
      local_f8 = 0;
      uStack_f0 = 0;
      local_e8 = 0;
      uStack_e0 = 0;
      local_d8 = 0;
      uStack_d0 = 0;
      local_c8 = 0;
      uStack_c0 = 0;
      local_b8 = 0;
      uStack_b0 = 0;
      local_a8 = 0;
      uStack_a0 = 0;
      local_98 = 0;
      uStack_90 = 0;
      local_88 = 0;
      uStack_80 = 0;
      local_78 = 0;
      uVar10 = FUN_140002ef0(local_1d0,&local_190);
      uVar10 = FUN_1400037b0(local_1b0,uVar10);
      FUN_140069be0(&local_108,uVar10);
      FUN_1400d3670(param_1);
      if (*(longlong *)(param_1 + 0x188) != 0) {
        LOCK();
        piVar1 = (int *)(*(longlong *)(param_1 + 0x188) + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      local_1f8 = *(undefined8 *)(param_1 + 0x180);
      uStack_1f0 = *(undefined8 *)(param_1 + 0x188);
      cVar3 = FUN_140069cf0(&local_108,&local_1f8,0);
      if (cVar3 == '\0') {
                    /* WARNING: Subroutine does not return */
        FUN_14012d570(5,0);
      }
      FUN_140030c30(&local_108);
      goto LAB_1400d15b7;
    }
  }
  ppppuVar13 = local_128;
  if (7 < local_110) {
    ppppuVar13 = local_128[0];
  }
  if (local_118 == 4) {
    puVar9 = &DAT_14034add0;
    lVar16 = 4;
    do {
      if (*(ushort *)((longlong)(ppppuVar13 + -0x280695ba) + (longlong)puVar9) != *puVar9) {
        iVar4 = 1;
        if (*(ushort *)((longlong)(ppppuVar13 + -0x280695ba) + (longlong)puVar9) < *puVar9) {
          iVar4 = -1;
        }
        goto LAB_1400d151b;
      }
      puVar9 = puVar9 + 1;
      lVar16 = lVar16 + -1;
    } while (lVar16 != 0);
    iVar4 = 0;
LAB_1400d151b:
    if (iVar4 == 0) {
      FUN_1402d2e00(&local_108,0,0xd0);
      uVar10 = FUN_140002ef0(local_1b0,&local_190);
      uVar10 = FUN_1400037b0(local_1d0,uVar10);
      FUN_14007d4d0(&local_108,uVar10);
      FUN_1400d3670(param_1);
      if (*(longlong *)(param_1 + 0x188) != 0) {
        LOCK();
        piVar1 = (int *)(*(longlong *)(param_1 + 0x188) + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      local_1f8 = *(undefined8 *)(param_1 + 0x180);
      uStack_1f0 = *(undefined8 *)(param_1 + 0x188);
      cVar3 = FUN_14007d5e0(&local_108,&local_1f8,0);
      if (cVar3 == '\0') {
                    /* WARNING: Subroutine does not return */
        FUN_14012d570(5,0);
      }
      FUN_140030d00(&local_108);
LAB_1400d15b7:
      uVar17 = 0;
      if (*(longlong *)(param_1 + 0x188) != 0) {
        LOCK();
        piVar1 = (int *)(*(longlong *)(param_1 + 0x188) + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      local_170 = *(longlong *)(param_1 + 0x180);
      plVar6 = *(longlong **)(param_1 + 0x188);
      plStack_168 = plVar6;
      if (plVar6 == (longlong *)0x0) {
        local_160 = 0;
        lStack_158 = 0;
        local_150 = 0;
      }
      else {
        LOCK();
        *(int *)(plVar6 + 1) = (int)plVar6[1] + 1;
        UNLOCK();
        local_160 = 0;
        lStack_158 = 0;
        local_150 = 0;
        LOCK();
        plVar12 = plVar6 + 1;
        lVar16 = *plVar12;
        *(int *)plVar12 = (int)*plVar12 + -1;
        UNLOCK();
        if ((int)lVar16 == 1) {
          uVar17 = (**(code **)*plVar6)(plVar6);
          LOCK();
          piVar1 = (int *)((longlong)plVar6 + 0xc);
          iVar4 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar4 == 1) {
            uVar17 = (**(code **)(*plVar6 + 8))(plVar6);
          }
        }
      }
      if (*(int *)(local_170 + 8) < 1) {
        cVar3 = FUN_140063ba0(&local_170);
        uVar17 = extraout_XMM0_Da;
        if (cVar3 != '\0') {
          uVar17 = FUN_140064720(&local_170);
        }
      }
      if (local_160 != lStack_158) {
        puVar11 = (undefined8 *)FUN_1400c0ae0(uVar17,&local_1d8,0x241);
        FUN_140100198(*puVar11,0x40,0);
        LOCK();
        piVar1 = (int *)(local_1d8 + -8);
        iVar4 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar4 < 2) {
          (**(code **)(**(longlong **)(local_1d8 + -0x18) + 8))();
        }
        plVar6 = (longlong *)(param_1 + 0x1e8);
        if (*plVar6 != *(longlong *)(param_1 + 0x1f0)) {
          FUN_1400648d0();
          *(longlong *)(param_1 + 0x1f0) = *plVar6;
        }
        if (plVar6 != &local_160) {
          FUN_1400d3bb0(plVar6,local_160,(lStack_158 - local_160) / 0x18);
        }
        plVar12 = (longlong *)FUN_14010423c();
        if (plVar12 == (longlong *)0x0) {
          lVar16 = 0;
        }
        else {
          lVar16 = (**(code **)(*plVar12 + 0xe8))(plVar12);
        }
        plVar12 = (longlong *)(lVar16 + 0x6d90);
        *(longlong *)(lVar16 + 0x7270) = param_1;
        FUN_1400b3a40(*plVar6,*(longlong *)(param_1 + 0x1f0),
                      (*(longlong *)(param_1 + 0x1f0) - *plVar6) / 0x18,plVar12);
        FUN_1400b23c0(plVar12);
        (**(code **)(*plVar12 + 0x448))(plVar12,1,0);
        FUN_1400fed54(plVar12);
        FUN_1401643b8(param_1,0,0x7002,0);
      }
      FUN_140048f50(*(longlong *)(param_1 + 0x180),*(longlong *)(param_1 + 0x180) + 0x328);
      FUN_1401643b8(param_1,0,0x7002,0);
      plVar6 = (longlong *)FUN_14010423c();
      if (plVar6 == (longlong *)0x0) {
        uVar10 = 0;
      }
      else {
        uVar10 = (**(code **)(*plVar6 + 0xe8))(plVar6);
      }
      uVar10 = FUN_1400e9a50(uVar10);
      local_1f8 = 0;
      uStack_1f0 = 0;
      local_1e8 = 0;
      local_1e0 = 0;
      FUN_140003b50(&local_1f8,&DAT_14034796c,0);
      FUN_140043840(uVar10,&local_1f8);
      FUN_140002a40(&local_1f8);
      FUN_140064840(&local_160);
      plVar6 = plStack_168;
      if (plStack_168 != (longlong *)0x0) {
        LOCK();
        plVar12 = plStack_168 + 1;
        lVar16 = *plVar12;
        *(int *)plVar12 = (int)*plVar12 + -1;
        UNLOCK();
        if ((int)lVar16 == 1) {
          (**(code **)*plStack_168)(plStack_168);
          LOCK();
          piVar1 = (int *)((longlong)plVar6 + 0xc);
          iVar4 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar4 == 1) {
            (**(code **)(*plVar6 + 8))(plVar6);
          }
        }
      }
      FUN_140002a40(local_128);
      FUN_140002a40(&local_148);
      FUN_140003430(&local_190);
      return 1;
    }
  }
                    /* WARNING: Subroutine does not return */
  FUN_14012d570(5,0);
}


=== FUN_1400301b0 1400301b0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400301b0(undefined4 *param_1,undefined8 param_2)

{
  int *piVar1;
  short *psVar2;
  char cVar3;
  int iVar4;
  int iVar5;
  longlong *plVar6;
  longlong *plVar7;
  longlong lVar8;
  undefined8 *puVar9;
  ulonglong uVar10;
  short *psVar11;
  short *psVar12;
  ushort *puVar13;
  undefined8 uVar14;
  longlong *plVar15;
  undefined8 *******pppppppuVar16;
  undefined2 *puVar17;
  short *psVar18;
  ulonglong uVar19;
  longlong lVar20;
  longlong *plVar21;
  undefined4 uVar22;
  undefined4 extraout_XMM0_Da;
  undefined4 uVar23;
  undefined1 auStack_8a8 [32];
  uint local_888;
  longlong local_880;
  undefined8 local_878;
  undefined4 local_870;
  undefined4 local_868;
  longlong local_858;
  longlong *plStack_850;
  longlong local_848;
  longlong lStack_840;
  undefined4 local_838;
  undefined8 local_830;
  undefined8 uStack_828;
  undefined8 local_820;
  undefined8 local_818;
  undefined8 local_810;
  undefined8 uStack_808;
  undefined8 local_800;
  undefined8 uStack_7f8;
  undefined8 local_7f0;
  undefined8 uStack_7e8;
  undefined8 local_7e0;
  undefined8 uStack_7d8;
  undefined8 local_7d0;
  undefined8 uStack_7c8;
  undefined8 local_7c0;
  undefined8 uStack_7b8;
  undefined8 local_7b0;
  undefined8 uStack_7a8;
  undefined8 local_7a0;
  undefined8 uStack_798;
  undefined1 local_790 [40];
  undefined8 local_768;
  longlong *plStack_760;
  undefined8 local_758;
  undefined8 uStack_750;
  undefined8 *******local_748;
  undefined8 uStack_740;
  ulonglong local_738;
  ulonglong local_730;
  undefined8 *******local_728;
  undefined8 uStack_720;
  longlong local_718;
  ulonglong local_710;
  undefined8 local_708;
  undefined8 uStack_700;
  undefined8 local_6f8;
  undefined8 uStack_6f0;
  undefined8 local_6e8;
  undefined8 uStack_6e0;
  undefined8 *******local_6d8 [2];
  longlong local_6c8;
  ulonglong local_6c0;
  undefined8 local_6b8;
  undefined8 uStack_6b0;
  undefined8 local_6a8;
  undefined8 uStack_6a0;
  undefined8 local_698;
  undefined8 uStack_690;
  undefined8 local_688;
  undefined8 uStack_680;
  undefined8 local_678;
  undefined8 uStack_670;
  undefined8 local_668;
  undefined8 uStack_660;
  undefined8 local_658;
  undefined8 uStack_650;
  undefined8 local_648;
  undefined8 uStack_640;
  undefined8 local_638;
  undefined8 uStack_630;
  undefined8 local_628;
  undefined1 local_5e8 [1424];
  ulonglong local_58;
  
  local_58 = DAT_1403f19c0 ^ (ulonglong)auStack_8a8;
  local_838 = 0;
  uVar22 = FUN_1402d2e00(local_5e8,0,0x590);
  plVar6 = (longlong *)FUN_1400c0ae0(uVar22,&local_858,0x15c);
  local_768 = 0;
  if ((*(longlong **)(*plVar6 + -0x18) == (longlong *)0x0) ||
     (plVar7 = (longlong *)(**(code **)(**(longlong **)(*plVar6 + -0x18) + 0x20))(),
     plVar7 == (longlong *)0x0)) {
    plVar7 = (longlong *)FUN_140101490();
    plVar7 = (longlong *)(**(code **)(*plVar7 + 0x20))(plVar7);
  }
  if (plVar7 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
    FUN_140005e10(0x80004005);
  }
  local_768 = (**(code **)(*plVar7 + 0x18))();
  local_768 = local_768 + 0x18;
  local_838 = 1;
  local_888 = 0x57;
  FUN_140008be0(&local_768,*plVar6,*(undefined4 *)(*plVar6 + -0x10),
                L" (*.ugc;*.sus)|*.ugc;*.sus|UMIGURI Chart (*.ugc)|*.ugc|Seaurchin Score (*.sus)|*.sus|||"
               );
  lVar8 = local_768;
  local_868 = 1;
  local_870 = 0;
  local_880 = local_768;
  local_888 = 0x2201004;
  local_878 = param_2;
  FUN_1401298e8(local_5e8,1,&DAT_14034796c,&DAT_14034796c);
  LOCK();
  piVar1 = (int *)(lVar8 + -8);
  iVar5 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  if (iVar5 < 2) {
    (**(code **)(**(longlong **)(lVar8 + -0x18) + 8))();
  }
  LOCK();
  piVar1 = (int *)(local_858 + -8);
  iVar5 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  if (iVar5 < 2) {
    (**(code **)(**(longlong **)(local_858 + -0x18) + 8))();
  }
  lVar8 = FUN_14012a628(local_5e8);
  if (lVar8 != 1) {
LAB_1400303f3:
    FUN_140129d00(local_5e8);
    return 0;
  }
  local_708 = 0;
  uStack_700 = 0;
  local_6f8 = 0;
  uStack_6f0 = 0;
  local_6e8 = 0;
  uStack_6e0 = 0;
  CStdioFile::CStdioFile((CStdioFile *)&local_708);
  puVar9 = (undefined8 *)FUN_14012a808(local_5e8,&local_858);
  iVar4 = FUN_14012c3c8(&local_708,*puVar9,0,0);
  LOCK();
  piVar1 = (int *)(local_858 + -8);
  iVar5 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  uVar22 = extraout_XMM0_Da;
  if (iVar5 < 2) {
    uVar22 = (**(code **)(**(longlong **)(local_858 + -0x18) + 8))();
  }
  if (iVar4 == 0) {
    puVar9 = (undefined8 *)FUN_1400c0ae0(uVar22,&local_858,0x15d);
    FUN_140100198(*puVar9,0x10,0);
    LOCK();
    piVar1 = (int *)(local_858 + -8);
    iVar5 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar5 < 2) {
      (**(code **)(**(longlong **)(local_858 + -0x18) + 8))();
    }
    CStdioFile::Abort((CStdioFile *)&local_708);
    FUN_14012c04c(&local_708);
    goto LAB_1400303f3;
  }
  uStack_740 = 0;
  local_738 = 0;
  local_730 = 0xf;
  local_748 = (undefined8 *******)0x0;
  uVar10 = FUN_14012c270(&local_708);
  if (local_738 < uVar10) {
    uVar19 = uVar10 - local_738;
    if (local_730 - local_738 < uVar19) {
      local_888 = local_888 & 0xffffff00;
      FUN_140003200(&local_748,uVar19);
    }
    else {
      pppppppuVar16 = &local_748;
      if (0xf < local_730) {
        pppppppuVar16 = local_748;
      }
      lVar8 = (longlong)pppppppuVar16 + local_738;
      local_738 = uVar10;
      FUN_1402d2e00(lVar8,0,uVar19);
      *(undefined1 *)(lVar8 + uVar19) = 0;
    }
  }
  else {
    pppppppuVar16 = &local_748;
    if (0xf < local_730) {
      pppppppuVar16 = local_748;
    }
    local_738 = uVar10;
    *(undefined1 *)((longlong)pppppppuVar16 + uVar10) = 0;
  }
  pppppppuVar16 = &local_748;
  if (0xf < local_730) {
    pppppppuVar16 = local_748;
  }
  FUN_14012c50c(&local_708,pppppppuVar16,uVar10 & 0xffffffff);
  FUN_14012c1c8(&local_708);
  plVar6 = (longlong *)FUN_14012cc48(&local_708,&local_858);
  lVar8 = -1;
  do {
    lVar8 = lVar8 + 1;
  } while (*(short *)(*plVar6 + lVar8 * 2) != 0);
  local_728 = (undefined8 *******)0x0;
  uStack_720 = 0;
  local_718 = 0;
  local_710 = 0;
  FUN_140003b50(&local_728);
  LOCK();
  piVar1 = (int *)(local_858 + -8);
  iVar5 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  if (iVar5 < 2) {
    (**(code **)(**(longlong **)(local_858 + -0x18) + 8))();
  }
  pppppppuVar16 = &local_728;
  if (7 < local_710) {
    pppppppuVar16 = local_728;
  }
  psVar18 = (short *)((longlong)pppppppuVar16 + local_718 * 2);
  psVar12 = psVar18;
  psVar11 = (short *)FUN_14000cac0();
  if (psVar11 != psVar12) {
    do {
      psVar2 = psVar18;
      if ((*psVar11 != 0x5c) && (*psVar11 != 0x2f)) break;
      psVar11 = psVar11 + 1;
    } while (psVar11 != psVar12);
    do {
      psVar18 = psVar2;
      if (psVar11 == psVar12) break;
      psVar12 = psVar18 + -1;
      if ((*psVar12 == 0x5c) || (psVar2 = psVar12, *psVar12 == 0x2f)) break;
    } while( true );
  }
  psVar12 = (short *)thunk_FUN_1400f0db0(psVar18);
  if ((psVar18 == psVar12) || (psVar11 = psVar12 + -1, psVar18 == psVar11)) {
LAB_140030617:
    psVar11 = psVar12;
  }
  else {
    if (*psVar11 != 0x2e) {
      for (psVar11 = psVar12 + -2; psVar18 != psVar11; psVar11 = psVar11 + -1) {
        if (*psVar11 == 0x2e) goto LAB_14003061a;
      }
      goto LAB_140030617;
    }
    if ((psVar18 == psVar12 + -2) && (psVar12[-2] == 0x2e)) goto LAB_140030617;
  }
LAB_14003061a:
  local_768 = 0;
  plStack_760 = (longlong *)0x0;
  local_758 = 0;
  uStack_750 = 0;
  FUN_140003b50(&local_768,psVar11,(longlong)psVar12 - (longlong)psVar11 >> 1);
  FUN_1400034a0(&local_830,&local_768);
  FUN_140034270(local_6d8,&local_830);
  FUN_140002a40(&local_830);
  FUN_140002a40(&local_768);
  local_768 = 0;
  plStack_760 = (longlong *)0x0;
  FUN_140034310(&local_768);
  pppppppuVar16 = local_6d8;
  if (7 < local_6c0) {
    pppppppuVar16 = local_6d8[0];
  }
  if (local_6c8 == 4) {
    puVar13 = &DAT_14034adc0;
    lVar8 = 4;
    do {
      if (*(ushort *)((longlong)(pppppppuVar16 + -0x280695b8) + (longlong)puVar13) != *puVar13) {
        iVar5 = 1;
        if (*(ushort *)((longlong)(pppppppuVar16 + -0x280695b8) + (longlong)puVar13) < *puVar13) {
          iVar5 = -1;
        }
        goto LAB_1400306ec;
      }
      puVar13 = puVar13 + 1;
      lVar8 = lVar8 + -1;
    } while (lVar8 != 0);
    iVar5 = 0;
LAB_1400306ec:
    if (iVar5 == 0) {
      local_6b8 = 0;
      uStack_6b0 = 0;
      local_6a8 = 0;
      uStack_6a0 = 0;
      local_698 = 0;
      uStack_690 = 0;
      local_688 = 0;
      uStack_680 = 0;
      local_678 = 0;
      uStack_670 = 0;
      local_668 = 0;
      uStack_660 = 0;
      local_658 = 0;
      uStack_650 = 0;
      local_648 = 0;
      uStack_640 = 0;
      local_638 = 0;
      uStack_630 = 0;
      local_628 = 0;
      uVar14 = FUN_140002ef0(&local_830,&local_748);
      uVar14 = FUN_1400037b0(&local_810,uVar14);
      FUN_140069be0(&local_6b8,uVar14);
      plVar6 = plStack_760;
      if (plStack_760 != (longlong *)0x0) {
        LOCK();
        *(int *)(plStack_760 + 1) = (int)plStack_760[1] + 1;
        UNLOCK();
      }
      uVar22 = (undefined4)local_768;
      uVar23 = local_768._4_4_;
      local_858 = local_768;
      plStack_850 = plStack_760;
      cVar3 = FUN_140069cf0(&local_6b8,&local_858,1);
      if (cVar3 == '\0') {
                    /* WARNING: Subroutine does not return */
        FUN_14012d570(5,0);
      }
      FUN_140030c30(&local_6b8);
      goto LAB_140030899;
    }
  }
  pppppppuVar16 = local_6d8;
  if (7 < local_6c0) {
    pppppppuVar16 = local_6d8[0];
  }
  if (local_6c8 == 4) {
    puVar13 = &DAT_14034add0;
    lVar8 = 4;
    do {
      if (*(ushort *)((longlong)(pppppppuVar16 + -0x280695ba) + (longlong)puVar13) != *puVar13) {
        iVar5 = 1;
        if (*(ushort *)((longlong)(pppppppuVar16 + -0x280695ba) + (longlong)puVar13) < *puVar13) {
          iVar5 = -1;
        }
        goto LAB_14003080b;
      }
      puVar13 = puVar13 + 1;
      lVar8 = lVar8 + -1;
    } while (lVar8 != 0);
    iVar5 = 0;
LAB_14003080b:
    if (iVar5 == 0) {
      FUN_1402d2e00(&local_6b8,0,0xd0);
      uVar14 = FUN_140002ef0(&local_830,&local_748);
      uVar14 = FUN_1400037b0(&local_810,uVar14);
      FUN_14007d4d0(&local_6b8,uVar14);
      plVar6 = plStack_760;
      if (plStack_760 != (longlong *)0x0) {
        LOCK();
        *(int *)(plStack_760 + 1) = (int)plStack_760[1] + 1;
        UNLOCK();
      }
      uVar22 = (undefined4)local_768;
      uVar23 = local_768._4_4_;
      local_858 = local_768;
      plStack_850 = plStack_760;
      cVar3 = FUN_14007d5e0(&local_6b8,&local_858,1);
      if (cVar3 == '\0') {
                    /* WARNING: Subroutine does not return */
        FUN_14012d570(5,0);
      }
      FUN_140030d00(&local_6b8);
LAB_140030899:
      lVar8 = CONCAT44(uVar23,uVar22);
      plVar7 = (longlong *)(lVar8 + 0x100);
      if ((longlong *)(param_1 + 2) != plVar7) {
        if (7 < *(ulonglong *)(lVar8 + 0x118)) {
          plVar7 = (longlong *)*plVar7;
        }
        FUN_14000cf80(param_1 + 2,plVar7,*(undefined8 *)(lVar8 + 0x110));
      }
      *param_1 = *(undefined4 *)(lVar8 + 0xb0);
      plVar7 = (longlong *)(lVar8 + 0x50);
      plVar15 = (longlong *)(lVar8 + 0x10);
      plVar21 = (longlong *)(lVar8 + 0xb8);
      switch(*(undefined4 *)(lVar8 + 0xb0)) {
      default:
        puVar17 = &DAT_14034a868;
        break;
      case 1:
        puVar17 = &DAT_14034a870;
        break;
      case 2:
        puVar17 = &DAT_14034a878;
        break;
      case 3:
        puVar17 = &DAT_14034a880;
        break;
      case 4:
        puVar17 = &DAT_14034a890;
        break;
      case 5:
        puVar17 = &DAT_14034a888;
      }
      local_830 = 0;
      uStack_828 = 0;
      local_820 = 0;
      local_818 = 0;
      lVar20 = -1;
      do {
        lVar20 = lVar20 + 1;
      } while (puVar17[lVar20] != 0);
      FUN_140003b50(&local_830);
      uVar14 = FUN_140007b30(local_790,&DAT_14034adf4,&local_830);
      puVar9 = (undefined8 *)FUN_140008910(uVar14,&DAT_14034adf0,1);
      local_810 = *puVar9;
      uStack_808 = puVar9[1];
      local_800 = puVar9[2];
      uStack_7f8 = puVar9[3];
      puVar9[2] = 0;
      puVar9[3] = 7;
      *(undefined2 *)puVar9 = 0;
      if (7 < *(ulonglong *)(lVar8 + 0xd0)) {
        plVar21 = (longlong *)*plVar21;
      }
      puVar9 = (undefined8 *)FUN_140008910(&local_810,plVar21,*(undefined8 *)(lVar8 + 200));
      local_7b0 = *puVar9;
      uStack_7a8 = puVar9[1];
      local_7a0 = puVar9[2];
      uStack_798 = puVar9[3];
      puVar9[2] = 0;
      puVar9[3] = 7;
      *(undefined2 *)puVar9 = 0;
      puVar9 = (undefined8 *)FUN_140008910(&local_7b0,&DAT_14034ade8,2);
      local_7d0 = *puVar9;
      uStack_7c8 = puVar9[1];
      local_7c0 = puVar9[2];
      uStack_7b8 = puVar9[3];
      puVar9[2] = 0;
      puVar9[3] = 7;
      *(undefined2 *)puVar9 = 0;
      if (7 < *(ulonglong *)(lVar8 + 0x28)) {
        plVar15 = (longlong *)*plVar15;
      }
      puVar9 = (undefined8 *)FUN_140008910(&local_7d0,plVar15,*(undefined8 *)(lVar8 + 0x20));
      local_7f0 = *puVar9;
      uStack_7e8 = puVar9[1];
      local_7e0 = puVar9[2];
      uStack_7d8 = puVar9[3];
      puVar9[2] = 0;
      puVar9[3] = 7;
      *(undefined2 *)puVar9 = 0;
      plVar15 = (longlong *)FUN_140008910(&local_7f0,&DAT_14034ade0,3);
      local_858 = *plVar15;
      plStack_850 = (longlong *)plVar15[1];
      local_848 = plVar15[2];
      lStack_840 = plVar15[3];
      plVar15[2] = 0;
      plVar15[3] = 7;
      *(undefined2 *)plVar15 = 0;
      if (7 < *(ulonglong *)(lVar8 + 0x68)) {
        plVar7 = (longlong *)*plVar7;
      }
      puVar9 = (undefined8 *)FUN_140008910(&local_858,plVar7,*(undefined8 *)(lVar8 + 0x60));
      local_768 = *puVar9;
      plStack_760 = (longlong *)puVar9[1];
      local_758 = puVar9[2];
      uStack_750 = puVar9[3];
      puVar9[2] = 0;
      puVar9[3] = 7;
      *(undefined2 *)puVar9 = 0;
      FUN_140003010(param_1 + 10,&local_768);
      FUN_140002a40(&local_768);
      FUN_140002a40(&local_858);
      FUN_140002a40(&local_7f0);
      FUN_140002a40(&local_7d0);
      FUN_140002a40(&local_7b0);
      FUN_140002a40(&local_810);
      FUN_140002a40(local_790);
      FUN_140002a40(&local_830);
      if (plVar6 != (longlong *)0x0) {
        LOCK();
        plVar7 = plVar6 + 1;
        lVar8 = *plVar7;
        *(int *)plVar7 = (int)*plVar7 + -1;
        UNLOCK();
        if ((int)lVar8 == 1) {
          (**(code **)*plVar6)(plVar6);
          LOCK();
          piVar1 = (int *)((longlong)plVar6 + 0xc);
          iVar5 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar5 == 1) {
            (**(code **)(*plVar6 + 8))(plVar6);
          }
        }
      }
      FUN_140002a40(local_6d8);
      FUN_140002a40(&local_728);
      FUN_140003430(&local_748);
      FUN_14012c04c(&local_708);
      FUN_140129d00(local_5e8);
      return 1;
    }
  }
                    /* WARNING: Subroutine does not return */
  FUN_14012d570(5,0);
}


